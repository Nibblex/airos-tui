#!/usr/bin/env python3
"""Compare what the Python program and the Rust one print for the same search (E02-REQ-43.2).

usage: python3 tests/compare_programs.py [--rust-flags "FLAGS"] [CASE ...]

Each case runs `airos-tui --discover …` or `airos-tui --active-scan …` with both, and their exit
codes, their standard output, their standard error and the entries of their debug.log must be the
same, but for:
- an uptime of the list, which may be MARGIN seconds apart;
- the usage that argparse writes above what is wrong in a command line, which the Rust one does not
  have;
- the folder that each one has for its data;
- in debug.log, its times, the version of the program, and the words of a request that failed,
  unless it had no answer or was refused; and of no answer over HTTPS, those of Python's _ssl
  (docs/design.md).
A case also says what must come of it, since two programs that find nothing print the same: the
exit code, and what it is there to see, such as a list, a message, or how many times each address
was asked and over how long. One address asked for 10 s is asked MOST times at most (INV-1). With
one or more CASE, only the cases whose names hold one of them run.

Each program of each case runs in a network namespace of its own (unshare -rn), with only
127.0.0.0/8 and, where there is an antenna, a Rust simulator of its own: its web at 127.0.0.20:8080
and Ubiquiti discovery at 127.0.0.1, where it always is, port 10001. Nothing leaves this computer
(INV-3). All of them run at the same time, so the whole takes about as long as the longest. No case
depends on how fast the computer is.

The Rust program is rust/'s debug build, or AIROS_TUI_BIN, and the simulator the debug build, or
AIROS_SIM_BIN. The first lines say which, and when each was built. Both must be today's code
(_binary.py): with a source newer than one of them, nothing is compared. --rust-flags are given to
the Rust program alone, after its own: with "--timeout 0" the comparison must fail.

Exit code: 0, no difference; 1, a difference, or the Rust one does not give what a case must see; 2,
it could not compare (the Python one does not give it, a simulator ended by itself, a binary is old
or is not there, or unshare, ip or setpriv is missing or not allowed). With several, 2 goes first.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shlex
import shutil
import signal
import socket
import stat
import subprocess
import sys
import tempfile
import threading
import time
import traceback
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from typing import NamedTuple

import _binary

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PYTHON_TUI = [sys.executable, "-m", "airos_tui"]
RUST_TUI, RUST_SIM = _binary.path(_binary.PROGRAM), _binary.path(_binary.SIMULATOR)
PORT = 10001                          # the one that discovery asks, always
QUERY = "01000000"
MARGIN = 300                          # seconds between the uptimes of the two simulators
PATIENCE = 120                        # seconds that a simulator has to start, or a program to end
MOST = 13                             # queries in 10 s, 0.8 s apart at least (both programs send
                                      # one a second on an idle computer, and more on a busy one)
SPREAD = 5                            # seconds that a range asked for 15 s takes, at least
ANTENNA, WEB = "127.0.0.20", 8080     # the simulator's web
SILENT = [f"127.0.0.{n}" for n in range(2, 7)]        # of 127.0.0.0/29, with the simulator at .1
# The ports at ANTENNA of four webs that are no antenna's: two that never answer, one asked over
# HTTP and one over HTTPS, one that closes each connection, and one that sends to an HTTPS that
# refuses (what each one says)
SILENCE, SILENCE_TLS, CLOSES, SENDS = 8001, 18443, 8002, 8003
NO_WEBS = {SILENCE: None, SILENCE_TLS: None, CLOSES: b"",
           SENDS: b"HTTP/1.1 302 Found\r\nLocation: https://"
           + f"{ANTENNA}:8004/\r\nContent-Length: 0\r\n\r\n".encode()}


class Case(NamedTuple):
    name: str
    args: list[str]                   # after `how`
    code: int
    seen: Callable[[dict], object]    # whether a result shows what the case is there to see
    env: dict[str, str] = {}
    antenna: bool = True              # whether there is a simulator
    silent: bool = False              # whether something that does not answer listens at SILENT
    no_raw: bool = False              # without CAP_NET_RAW
    interrupt: bool = False           # one Ctrl+C once it has asked twice
    ignores: bool = False             # with Ctrl+C ignored since before it starts
    data_is_a_file: bool = False      # $XDG_DATA_HOME
    how: list[str] = ["--discover"]   # what makes it search
    airos: int = 8                    # the simulator's version
    discovery: bool = True            # whether the simulator answers discovery
    stuck: bool = False               # whether webs that never answer are beside the antenna's
    no_webs: bool = False             # whether NO_WEBS are there


def lists_it(r):
    """Whether the table has the simulator's antenna and nothing else."""
    lines = r["out"].splitlines()
    return len(lines) == 2 and "127.0.0.20" in lines[1] and "AP-North-Tower" in lines[1]


def json_has_it(r):
    return [d["ip"] for d in json.loads(r["out"])] == ["127.0.0.20"]


def says(text) -> Callable[[dict], object]:
    return lambda r: not r["out"] and text in r["err"]


def asked_in_turn(r):
    """Whether each address that does not answer was asked twice, and the one that does, once, and
    not all at the same time."""
    silent = {ip: [data for _, data in came] for ip, came in r["silent"].items()}
    if not lists_it(r) or r["asked"] != [QUERY] or silent != {ip: [QUERY] * 2 for ip in SILENT}:
        return False
    times = [when for came in r["silent"].values() for when, _ in came]
    return max(times) - min(times) >= SPREAD


def found_by(how: str, **more) -> Callable[[dict], object]:
    """Whether the list, as a table or as JSON, has ANTENNA alone, found by that (as the table says
    it), and its web says that too."""
    def seen(r):
        if not r["out"].startswith("["):
            lines = r["out"].splitlines()
            return len(lines) == 2 and lines[1].startswith(ANTENNA) and lines[1].endswith(how)
        [device] = json.loads(r["out"])
        names = {"ubnt": "Ubiquiti", "web": f"web http:{WEB}"}
        return (device["ip"] == ANTENNA and ", ".join(names[p] for p in device["protocols"]) == how
                and device["web"]["url"] == f"http://{ANTENNA}:{WEB}"
                and all(device["web"][key] == value for key, value in more.items()))
    return seen


def logs_each_request(r):
    """Whether debug.log has the seven requests that it takes to find ANTENNA after NO_WEBS, each
    with its answer or its failure."""
    came = [line for line in r["entries"].splitlines() if line.startswith("(time) GET ")]
    public = "/api/info/public →"
    expected = [f"http://{ANTENNA}:{SILENCE}{public} TimeoutError: timed out (",
                f"https://{ANTENNA}:{SILENCE_TLS}{public} TimeoutError: timed out (",
                f"http://{ANTENNA}:{CLOSES}{public} (failed) (",
                f"https://{ANTENNA}:{CLOSES}{public} (failed) (",
                f"http://{ANTENNA}:{SENDS}{public} 302 (",
                f"https://{ANTENNA}:8004{public} ConnectionRefusedError: [Errno 111] Connection "
                "refused (", f"http://{ANTENNA}:{WEB}{public} 200 ("]
    return (lists_it_by_its_web(r) and len(came) == len(expected)
            and all(line.startswith(f"(time) GET {start}") for line, start in zip(came, expected)))


WEB_ALONE = f"web http:{WEB}"
lists_it_by_its_web = found_by(WEB_ALONE)
ACTIVE, BOTH = ["--active-scan"], ["--discover", "--active-scan"]
AT_WEB = ["--target", ANTENNA, "--ports", str(WEB), "--timeout", "1"]
TARGET = ["--target", "127.0.0.1", "--timeout", "10"]
NOBODY = ["--target", "127.0.0.9"]
INTERRUPTED = "Interrupted: showing what was found so far."
NOT_FOUND = "No airOS antenna answered on 127.0.0.9."
NOT_HEARD = "No CDP or LLDP announcement was heard either."
NO_ES = "No respondió ninguna antena airOS en 127.0.0.9."
HINT = "The active search (--active-scan) also finds antennas with discovery off"
HINT_ES = "La búsqueda activa (--active-scan) encuentra también las antenas"
NO_PORTS = "airos-tui: error: argument --ports: ports from 1 to 65535, separated by commas\n"
NO_RANGE = "is not a valid range"
NO_NAME = "is not an IP or a name that can be resolved"
CASES = [
    Case("the list, as a table", TARGET, 0, lists_it),
    Case("the list, as JSON", [*TARGET, "--json"], 0, json_has_it),
    Case("the list, in Spanish", [*TARGET, "--lang", "es"], 0,
         lambda r: lists_it(r) and "Nombre" in r["out"]),
    Case("IP:port, as to connect", ["http://127.0.0.1:8080/", "--timeout", "10"], 0, lists_it),
    Case("a range elsewhere, address by address", ["--target", "127.0.0.0/29", "--timeout", "15"],
         0, asked_in_turn, silent=True),
    *(Case(f"a bad target: {what}", ["--target", target], 2, says(text), antenna=False)
      for what, target, text in (
          ("a range too big", "10.0.0.0/8", "has 16777216 addresses"),
          ("no range", "10.0.0.0/33", NO_RANGE),
          ("IPv6", "::1", NO_NAME),
          ("no URL", "http://[x", NO_NAME),
          ("a name that does not resolve", "no-such-antenna.invalid", NO_NAME),
          ("an empty label", "a..b", NO_NAME),
          ("a label of 64 letters", "x" * 64, NO_NAME))),
    Case("a bad target, in Spanish", ["--target", "10.0.0.0/8", "--lang=es"], 2,
         says("tiene 16777216 direcciones"), antenna=False),
    Case("CDP and LLDP with no privilege", [*TARGET, "--listen", "3"], 0,
         lambda r: lists_it(r) and "that needs root (sudo) or the CAP_NET_RAW" in r["err"],
         no_raw=True),
    Case("Ctrl+C", ["--target", "127.0.0.1", "--timeout", "600"], 0,
         lambda r: lists_it(r) and INTERRUPTED in r["err"], interrupt=True),
    Case("Ctrl+C, ignored", TARGET, 0,
         lambda r: lists_it(r) and INTERRUPTED not in r["err"] and len(r["asked"]) > 4,
         interrupt=True, ignores=True),
    *(Case(f"an odd time: {option} {value}", [*NOBODY, option, value, *more], 1, says(NOT_FOUND),
           antenna=False)
      for option, value, *more in (("--timeout", "nan"), ("--timeout", "-1"), ("--timeout", "0"),
                                   ("--timeout", "1e-3"),
                                   ("--listen", "-1", "--timeout", "0"))),
    Case("nobody, and the hint", [*NOBODY, "--timeout", "0"], 1,
         lambda r: says(NOT_FOUND)(r) and HINT in r["err"], antenna=False),
    Case("nobody, with --lang es", [*NOBODY, "--timeout", "1", "--lang", "es"], 1,
         lambda r: says(NO_ES)(r) and HINT_ES in r["err"], antenna=False),
    Case("nobody, with AIROS_LANG=es", [*NOBODY, "--timeout", "1"], 1, says(NO_ES),
         {"AIROS_LANG": "es"}, antenna=False),
    Case("nobody, with LANG=es_AR.UTF-8", [*NOBODY, "--timeout", "1"], 1, says(NO_ES),
         {"AIROS_LANG": "", "LANG": "es_AR.UTF-8"}, antenna=False),
    Case("nobody, with two --lang", [*NOBODY, "--timeout", "0", "--lang", "en", "--lang", "es"], 1,
         says(NO_ES), antenna=False),
    Case("nobody, nor by CDP or LLDP", [*NOBODY, "--timeout", "0", "--listen", "1"], 1,
         lambda r: says(NOT_FOUND)(r) and NOT_HEARD in r["err"], antenna=False),
    Case("nobody, as JSON", [*NOBODY, "--timeout", "0", "--json"], 1,
         lambda r: r["out"] == "[]\n" and not r["err"], antenna=False),
    Case("the debug log", [*TARGET, "--debug"], 0,
         lambda r: lists_it(r) and r["log"] == "0600"
         and r["err"].endswith("answered: <data>/airos-tui/debug.log\n")),
    Case("the debug log, with a bad target", ["--target", "10.0.0.0/8", "--debug"], 2,
         lambda r: says("has 16777216 addresses")(r) and r["log"] == "0600"
         and r["err"].endswith("answered: <data>/airos-tui/debug.log\n"), antenna=False),
    Case("a debug log that cannot be opened", [*TARGET, "--debug"], 1,
         says("Could not save <data>/airos-tui/debug.log: Not a directory"), antenna=False,
         data_is_a_file=True),
    # (the active search)
    *(Case(f"by its web: airOS {airos}, {' '.join([*how, *more])}", [*AT_WEB, *more], 0,
           found_by(WEB_ALONE, airos=str(airos)), how=how, airos=airos, discovery=False)
      for airos in (8, 6) for how in (ACTIVE, BOTH) for more in ([], ["--json"])),
    Case("by its web, in Spanish", [*AT_WEB, "--lang", "es"], 0,
         lambda r: lists_it_by_its_web(r) and "Descubierto por" in r["out"]
         and "Búsqueda activa: preguntando a 1 direcciones" in r["err"], how=ACTIVE),
    *(Case(f"by discovery and by its web{''.join(f', {m}' for m in more)}",
           ["--target", "127.0.0.0/27", "--ports", str(WEB), "--timeout", "10", *more], 0,
           found_by(f"Ubiquiti, {WEB_ALONE}", airos="8"), how=ACTIVE) for more in ([], ["--json"])),
    Case("nobody by its web, and no hint", [*NOBODY, "--ports", str(WEB), "--timeout", "0"], 1,
         lambda r: says(NOT_FOUND)(r) and "--active-scan" not in r["err"], antenna=False,
         how=ACTIVE),
    *(Case(f"a bad target of the active search: {target}", ["--target", target], 2, says(text),
           antenna=False, how=ACTIVE)
      for target, text in (("10.0.0.0/8", "the active search asks them one by one, 1024 at most"),
                           ("10.0.0.0/33", NO_RANGE), ("a..b", NO_NAME))),
    *(Case(f"bad ports: {ports!r}", ["--ports", ports], 2, says(NO_PORTS), antenna=False,
           how=ACTIVE)
      for ports in ("0", "443,x", "", "70000")),
    Case("bad ports, in Spanish", ["--ports", "0", "--lang", "es"], 2,
         says("puertos del 1 al 65535, separados por comas"), antenna=False, how=ACTIVE),
    Case("the debug log of the active search",
         ["--target", ANTENNA, "--timeout", "1", "--debug", "--ports",
          ",".join(str(port) for port in (*NO_WEBS, WEB))], 0, logs_each_request, how=ACTIVE,
         no_webs=True),
    Case("Ctrl+C in the active search",
         ["--target", "127.0.0.0/27", "--ports", str(WEB), "--timeout", "600"], 0,
         lambda r: found_by(f"Ubiquiti, {WEB_ALONE}")(r) and INTERRUPTED in r["err"], how=ACTIVE,
         stuck=True, interrupt=True),
]


# -- inside a namespace ------------------------------------------------------------------------

def inside(folder: str, case: dict, command: list[str]) -> dict:
    """Runs a program in this namespace, with what its case asks for around it: what came of it, or
    {"failed": why}."""
    up = subprocess.run(["ip", "link", "set", "lo", "up"], capture_output=True, text=True)
    if up.returncode:
        return {"failed": f"ip link set lo up: {up.stderr.strip()}"}
    data, journal = os.path.join(folder, "data"), os.path.join(folder, "journal")
    if case["data_is_a_file"]:
        open(data, "w").close()
    else:
        os.mkdir(data)
    # (as from a terminal, also when this runs in the background of a script, which ignores it)
    signal.signal(signal.SIGINT, signal.default_int_handler)
    simulator = None
    if case["antenna"]:
        simulator = subprocess.Popen(
            [RUST_SIM, "--airos", str(case["airos"]), "--port", str(WEB), "--mgmt-ip", ANTENNA,
             *(["--discovery", str(PORT)] if case["discovery"] else []), "--journal", journal],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
            stderr=open(os.path.join(folder, "simulator"), "w"))
    try:
        late = time.monotonic() + PATIENCE
        while simulator and not listens(case["discovery"]):
            if simulator.poll() is not None or time.monotonic() > late:
                return {"failed": "the simulator does not listen: " + simulator_said(folder)}
            time.sleep(0.02)
        silent = {ip: listen(ip) for ip in SILENT} if case["silent"] else {}
        stuck = [serve(ip, WEB, None) for ip in SILENT] if case["stuck"] else []
        if case["no_webs"]:
            for port, answer in NO_WEBS.items():
                serve(ANTENNA, port, answer)
        result = run(case, command, data, journal, stuck)
        if simulator and simulator.poll() is not None:
            return {"failed": "the simulator ended by itself: " + simulator_said(folder)}
        log = os.path.join(data, "airos-tui", "debug.log")
        saved = os.path.exists(log)
        return {**result, "asked": asked(journal), "silent": silent,
                "log": f"{stat.S_IMODE(os.stat(log).st_mode):04o}" if saved else "",
                "entries": entries(open(log, encoding="utf-8").read()) if saved else ""}
    finally:
        if simulator:
            simulator.kill()
            simulator.wait()


def simulator_said(folder: str) -> str:
    return open(os.path.join(folder, "simulator"), encoding="utf-8").read().strip()[-2000:]


def listens(discovery: bool) -> bool:
    """Whether somebody listens at discovery's port or, without it, at the web's."""
    table, port = ("udp", PORT) if discovery else ("tcp", WEB)
    return any(line.split()[1].endswith(f":{port:04X}") for line in
               open(f"/proc/net/{table}", encoding="ascii") if ":" in line.split()[1])


def serve(ip: str, port: int, answer: bytes | None) -> list[float]:
    """A web that gives each connection that answer once it has asked, and closes; with None, it
    never answers. When each one came, in a list that grows."""
    server, came = socket.create_server((ip, port)), []

    def accept():
        kept = []
        while True:
            client = server.accept()[0]
            came.append(time.monotonic())
            kept.append(client)
            if answer is not None:
                client.recv(65536)
                client.sendall(answer)
                kept.pop().close()
    threading.Thread(target=accept, daemon=True).start()
    return came


# What differs between two logs of the same requests: when each line was written, how long an answer
# took, the program's version, the simulator's date, what Python's _ssl says of no answer, and the
# words of a failure, but those of no answer and of a connection refused.
LOG = ((r"^(airos-tui --debug, )[\d: -]{19}:", r"\1(time):"),
       (r"^\d\d:\d\d:\d\d\.\d{3} ", "(time) "),
       (r"(?<=\()\d+\.\d\d(?= s(, \d+ bytes)?\)$)", "(time)"),
       (r"(?<=User-Agent: airos-tui/)\S+$", "(version)"),
       (r"(?<=  < Date: ).*$", "(date)"),
       (r"(?<= → TimeoutError: )(_ssl\.c:\d+: The handshake|The read) operation timed out"
        r"(?= \()", "timed out"),
       (r"(?<= → )(?!\d{3} \(|TimeoutError: timed out \(|ConnectionRefusedError: \[Errno 111\] "
        r"Connection refused \().*(?= \(\(time\) s\)$)", "(failed)"))


def entries(log: str) -> str:
    """What is compared of a debug.log."""
    for pattern, text in LOG:
        log = re.sub(pattern, text, log, flags=re.M)
    return log


def listen(ip: str) -> list[tuple[float, str]]:
    """The datagrams that come to discovery's port at that address from now on, each with when it
    came, in a list that grows: nobody answers them."""
    s, came = socket.socket(socket.AF_INET, socket.SOCK_DGRAM), []
    s.bind((ip, PORT))

    def hear():
        while True:
            data = s.recv(2048).hex()
            came.append((time.monotonic(), data))
    threading.Thread(target=hear, daemon=True).start()
    return came


def asked(journal: str) -> list[str]:
    """The datagrams that the simulator got so far."""
    if not os.path.exists(journal):
        return []
    lines = open(journal, encoding="utf-8").read().split("\n")[:-1]   # (whole ones)
    return [entry["data"] for entry in map(json.loads, lines) if entry["kind"] == "udp"]


def run(case: dict, command: list[str], data: str, journal: str, stuck: list[list[float]]) -> dict:
    """The program's exit code (none if it had to be killed) and what it wrote. `stuck`: the
    connections that each web that never answers gets."""
    env = {k: v for k, v in os.environ.items() if not k.startswith(("AIROS_", "LC_", "LANG"))}
    env |= {"AIROS_LANG": "en", "PYTHONUTF8": "1", "XDG_DATA_HOME": data, **case["env"]}
    if case["no_raw"]:
        command = ["setpriv", "--bounding-set=-net_raw", *command]
    if case["ignores"]:
        signal.signal(signal.SIGINT, signal.SIG_IGN)            # (what it starts with it, too)
    program = subprocess.Popen(command, cwd=ROOT, env=env, text=True, encoding="utf-8",
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE)
    if case["interrupt"]:
        # (at its second query, it has read the answer to the first one; in the second round of the
        # active search, it has what the first one found)
        late = time.monotonic() + PATIENCE
        while ((max(map(len, stuck)) if stuck else len(asked(journal))) < 2
               and program.poll() is None and time.monotonic() < late):
            time.sleep(0.02)
        program.send_signal(signal.SIGINT)
    try:
        out, err = program.communicate(timeout=PATIENCE)
    except subprocess.TimeoutExpired:
        program.kill()
        out, err = program.communicate()
        return {"code": None, "out": out, "err": err.replace(data, "<data>")}
    return {"code": program.returncode, "out": out, "err": err.replace(data, "<data>")}


# -- outside -------------------------------------------------------------------------------------

def result_of(case: Case, command: list[str]) -> dict:
    """What came of a program in a namespace of its own."""
    asks = {k: v for k, v in case._asdict().items() if k not in ("name", "args", "code", "seen")}
    with tempfile.TemporaryDirectory(prefix="airos-tui-programs-") as folder:
        # (-E -s, and not -I, which would not find _binary.py beside this script)
        r = subprocess.run(["unshare", "-rn", sys.executable, "-E", "-s", os.path.abspath(__file__),
                            "--inside", folder, json.dumps(asks), *command],
                           stdin=subprocess.DEVNULL, capture_output=True, text=True)
    try:
        return json.loads(r.stdout)
    except ValueError:
        return {"failed": r.stderr.strip()[-2000:] or f"its namespace ended with {r.returncode}"}


def unlike(r: dict, case: Case) -> str | None:
    """Why a result is not what its case must see."""
    if r["code"] is None:
        return f"it did not end in {PATIENCE} s"
    if r["code"] != case.code:
        return f"it ended with {r['code']}, not {case.code}"
    if case.antenna and "10" in case.args and len(r["asked"]) > MOST:
        return f"it asked {len(r['asked'])} times in 10 s, and {MOST} is the most"
    try:
        return None if case.seen(r) else "it does not show what this case is there to see"
    except (ValueError, KeyError, TypeError) as e:              # (a list that is no JSON)
        return f"its list cannot be read: {type(e).__name__}: {e}"


UPTIME = re.compile(r'(?<="uptime": )(\d+)|(?:(\d+) d )?(\d\d):(\d\d):(\d\d)(?=  )')


def comparable(r: dict) -> tuple[str, list[int]]:
    """What is compared of a result, and the uptimes that were in it, in seconds."""
    uptimes = []

    def uptime(found):
        whole, days, *clock = found.groups()
        h, m, s = (int(n or 0) for n in clock)
        uptimes.append(int(whole) if whole else int(days or 0) * 86400 + h * 3600 + m * 60 + s)
        return "<uptime>"
    out = UPTIME.sub(uptime, r["out"])
    return (f"exit code {r['code']}\n-- standard output:\n{out}-- standard error:\n{r['err']}"
            f"-- debug.log:\n{r['entries']}", uptimes)


USAGE = re.compile(r"\A(?:usage|uso): .*?^(?=airos-tui: error: )", re.M | re.S)


def difference(theirs: dict, ours: dict) -> str | None:
    """What differs between the Python's result, but for its usage, and the Rust's."""
    theirs = {**theirs, "err": USAGE.sub("", theirs["err"])}
    (a, up_a), (b, up_b) = comparable(theirs), comparable(ours)
    if a != b:
        return f"they differ\n-- the Python one: {a}\n-- the Rust one: {b}"
    if any(abs(x - y) > MARGIN for x, y in zip(up_a, up_b)):
        return f"the uptimes are too far apart: {up_a} s and {up_b} s"
    return None


def compare(case: Case, rust_flags: list[str]) -> tuple[str | None, str | None]:
    """What differs in a case, and why it could not be compared."""
    args = [*case.how, *case.args]
    with ThreadPoolExecutor(2) as pool:
        theirs, ours = pool.map(result_of, (case, case), (
            [*PYTHON_TUI, *args], [RUST_TUI, *args, *rust_flags]))
    for name, r in (("Python", theirs), ("Rust", ours)):
        if "failed" in r:
            return None, f"the {name} one: {r['failed']}"
    wrong = unlike(theirs, case)
    if wrong:
        return None, f"the Python one: {wrong}\n{comparable(theirs)[0]}{theirs['asked']}"
    differs, wrong = difference(theirs, ours), unlike(ours, case)
    if wrong and not differs:
        differs = f"the Rust one: {wrong}\n{comparable(ours)[0]}{ours['asked']} {ours['silent']}"
    return differs, None


def main() -> int:
    if sys.argv[1:2] == ["--inside"]:
        folder, case, *command = sys.argv[2:]
        print(json.dumps(inside(folder, json.loads(case), command)), flush=True)
        return 0
    ap = argparse.ArgumentParser(
        description="Compare what the Python program and the Rust one print for the same search.")
    ap.add_argument("cases", nargs="*", metavar="CASE",
                    help="only the cases whose names hold one of these")
    ap.add_argument("--rust-flags", default="", metavar="FLAGS",
                    help="more flags for the Rust program alone, to see the comparison fail")
    args = ap.parse_args()
    cases = [case for case in CASES
             if not args.cases or any(name in case.name for name in args.cases)]
    if not cases:
        ap.error("no case has that name")
    tools = [f"there is no {tool}" for tool in ("unshare", "ip", "setpriv")
             if not shutil.which(tool)]
    wrong = None
    for name, binary in ((_binary.PROGRAM, RUST_TUI), (_binary.SIMULATOR, RUST_SIM)):
        wrong = wrong or _binary.missing(name) or _binary.outdated(binary, name)
    if wrong or tools:
        print(f"cannot compare: {wrong or tools[0]}", file=sys.stderr)
        return 2
    print(f"the Rust program: {_binary.described(RUST_TUI)}")
    print(f"its simulator: {_binary.described(RUST_SIM)}", flush=True)
    started, flags = time.monotonic(), shlex.split(args.rust_flags)
    with ThreadPoolExecutor(len(cases)) as pool:
        results = list(pool.map(lambda case: compare(case, flags), cases))
    different = failed = 0
    for case, (differs, why) in zip(cases, results):
        print(f"{'DIFFERENCE' if differs else 'CANNOT COMPARE' if why else 'equal':<15}"
              f"{case.name}")
        if differs or why:
            print(f"  {shlex.join([*case.how, *case.args])}\n  "
                  + (differs or why).rstrip("\n").replace("\n", "\n  "))
        different += bool(differs)
        failed += bool(why)
    print(f"{len(cases)} cases in {time.monotonic() - started:.0f} s: {different} differ, {failed} "
          "could not be compared")
    return 2 if failed else 1 if different else 0


if __name__ == "__main__":
    try:
        code = main()
    except Exception:                             # (1 would say that they differ)
        traceback.print_exc()
        code = 2
    sys.exit(code)
