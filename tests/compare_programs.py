#!/usr/bin/env python3
"""Compare what the Python program and the Rust one print for the same search (E02-REQ-43.2).

usage: python3 tests/compare_programs.py [--rust-flags "FLAGS"] [CASE ...]

Each case runs `airos-tui --discover …` with both, and their exit codes, their standard output and
their standard error must be the same, but for:
- an uptime of the list, which may be MARGIN seconds apart;
- the hint of the Python one that names --active-scan, which the Rust one does not have until E02's
  story 8;
- the folder that each one has for its data.
A case also says what must come of it, since two programs that find nothing print the same: the
exit code, and what it is there to see, such as a list, a message, or how many times each address
was asked and over how long. One address asked for 10 s is asked MOST times at most (INV-1). With
one or more CASE, only the cases whose names hold one of them run.

Each program of each case runs in a network namespace of its own (unshare -rn), with only
127.0.0.0/8 and, where there is an antenna, a Rust simulator of its own at 127.0.0.1, where
discovery always asks: port 10001. Nothing leaves this computer (INV-3). All of them run at the same
time, so the whole takes about as long as the longest. No case depends on how fast the computer is.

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
MOST = 11                             # queries in 10 s: one a second (a slow computer sends fewer)
SPREAD = 5                            # seconds that a range asked for 15 s takes, at least
HINT = "--active-scan"                # (what the line of the hint holds, in both languages)
SILENT = [f"127.0.0.{n}" for n in range(2, 7)]        # of 127.0.0.0/29, with the simulator at .1


class Case(NamedTuple):
    name: str
    args: list[str]                   # after --discover
    code: int
    seen: Callable[[dict], object]    # whether a result shows what the case is there to see
    env: dict[str, str] = {}
    antenna: bool = True              # whether there is a simulator
    silent: bool = False              # whether something that does not answer listens at SILENT
    no_raw: bool = False              # without CAP_NET_RAW
    interrupt: bool = False           # one Ctrl+C once it has asked twice
    ignores: bool = False             # with Ctrl+C ignored since before it starts
    data_is_a_file: bool = False      # $XDG_DATA_HOME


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


TARGET = ["--target", "127.0.0.1", "--timeout", "10"]
NOBODY = ["--target", "127.0.0.9"]
INTERRUPTED = "Interrupted: showing what was found so far."
NOT_FOUND = "No airOS antenna answered on 127.0.0.9."
NOT_HEARD = "No CDP or LLDP announcement was heard either."
NO_ES = "No respondió ninguna antena airOS en 127.0.0.9."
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
    Case("nobody, with --lang es", [*NOBODY, "--timeout", "1", "--lang", "es"], 1, says(NO_ES),
         antenna=False),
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
            [RUST_SIM, "--port", "8080", "--mgmt-ip", "127.0.0.20", "--discovery", str(PORT),
             "--journal", journal], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
            stderr=open(os.path.join(folder, "simulator"), "w"))
    try:
        late = time.monotonic() + PATIENCE
        while simulator and not listens():
            if simulator.poll() is not None or time.monotonic() > late:
                return {"failed": "the simulator does not listen: " + simulator_said(folder)}
            time.sleep(0.02)
        silent = {ip: listen(ip) for ip in SILENT} if case["silent"] else {}
        result = run(case, command, data, journal)
        if simulator and simulator.poll() is not None:
            return {"failed": "the simulator ended by itself: " + simulator_said(folder)}
        log = os.path.join(data, "airos-tui", "debug.log")
        return {**result, "asked": asked(journal), "silent": silent,
                "log": f"{stat.S_IMODE(os.stat(log).st_mode):04o}" if os.path.exists(log) else ""}
    finally:
        if simulator:
            simulator.kill()
            simulator.wait()


def simulator_said(folder: str) -> str:
    return open(os.path.join(folder, "simulator"), encoding="utf-8").read().strip()[-2000:]


def listens() -> bool:
    """Whether somebody listens at discovery's port."""
    return any(line.split()[1].endswith(f":{PORT:04X}") for line in
               open("/proc/net/udp", encoding="ascii") if ":" in line.split()[1])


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


def run(case: dict, command: list[str], data: str, journal: str) -> dict:
    """The program's exit code (none if it had to be killed) and what it wrote."""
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
        # (at its second query, it has read the answer to the first one)
        late = time.monotonic() + PATIENCE
        while len(asked(journal)) < 2 and program.poll() is None and time.monotonic() < late:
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
    return (f"exit code {r['code']}\n-- standard output:\n{out}-- standard error:\n{r['err']}",
            uptimes)


def difference(theirs: dict, ours: dict) -> str | None:
    """What differs between the Python's result, but for the line of its hint, and the Rust's."""
    said = theirs["err"].splitlines(keepends=True)
    theirs = {**theirs, "err": "".join(line for line in said if HINT not in line)}
    (a, up_a), (b, up_b) = comparable(theirs), comparable(ours)
    if a != b:
        return f"they differ\n-- the Python one: {a}\n-- the Rust one: {b}"
    if any(abs(x - y) > MARGIN for x, y in zip(up_a, up_b)):
        return f"the uptimes are too far apart: {up_a} s and {up_b} s"
    return None


def compare(case: Case, rust_flags: list[str]) -> tuple[str | None, str | None]:
    """What differs in a case, and why it could not be compared."""
    args = ["--discover", *case.args]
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
            print(f"  --discover {shlex.join(case.args)}\n  "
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
