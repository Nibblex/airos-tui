"""What compare_programs.py, compare_journals.py and compare_random.py share: how they run a program
apart, and how they say what came of it.

Apart is in a network namespace of its own (unshare -rn), with only 127.0.0.0/8, so nothing leaves
this computer (INV-3), and with a Data folder of its own and, but for compare_random.py, a Rust
simulator. The script starts itself again there (result_of, and then its inside(), by run), since
what listens beside a program, the simulator and the small webs of serve(), must be in its namespace
too. It imports nothing of the tests but _binary.py."""
from __future__ import annotations

import argparse
import contextlib
import json
import os
import shlex
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import traceback
from collections.abc import Callable, Iterator
from concurrent.futures import ThreadPoolExecutor

import _binary

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PYTHON_TUI = [sys.executable, "-m", "airos_tui"]           # (from ROOT, where start() runs it)
RUST_TUI, RUST_SIM = _binary.path(_binary.PROGRAM), _binary.path(_binary.SIMULATOR)
DISCOVERY = 10001                     # the port that discovery asks, always
QUERY = "01000000"                    # what it asks with
PATIENCE = 120                        # seconds that a simulator has to start, or a program to end


class Failed(Exception):
    """Why a program could not be run as its case asks."""


# -- outside ---------------------------------------------------------------------------------------

def result_of(script: str, case: dict, command: list[str]) -> dict:
    """What came of a program in a namespace of its own, where that script's inside() runs it with
    what its case asks for around it; or {"failed": why}."""
    with tempfile.TemporaryDirectory(prefix="airos-tui-apart-") as folder:
        # (-E -s, and not -I, which would not find this module beside the script)
        r = subprocess.run(["unshare", "-rn", sys.executable, "-E", "-s", os.path.abspath(script),
                            "--inside", folder, json.dumps(case), *command],
                           stdin=subprocess.DEVNULL, capture_output=True, text=True)
    try:
        return json.loads(r.stdout)
    except ValueError:
        return {"failed": r.stderr.strip()[-2000:] or f"its namespace ended with {r.returncode}"}


def chosen(ap: argparse.ArgumentParser, cases: list, names: list[str]) -> list:
    """The cases whose names hold one of these, or all of them with none."""
    some = [case for case in cases if not names or any(name in case.name for name in names)]
    if not some:
        ap.error("no case has that name")
    return some


def cannot_compare(binaries: list[str], tools: list[str]) -> str | None:
    """Why nothing can be compared: one of those binaries (_binary.py's names) is not there or is
    not today's code, or one of those tools is not there."""
    for name in binaries:
        wrong = _binary.missing(name) or _binary.outdated(_binary.path(name), name)
        if wrong:
            return wrong
    return next((f"there is no {tool}" for tool in tools if not shutil.which(tool)), None)


def verdict(cases: list, args_of: Callable, compare: Callable) -> int:
    """Compares every case, all at the same time, and says what came of each one. `compare` gives
    what differs in a case, if something does, and why it could not be compared, if it could not.
    The exit code: 0, no difference; 1, a difference; 2, one that could not be compared, whatever
    the others gave."""
    started = time.monotonic()
    with ThreadPoolExecutor(len(cases)) as pool:
        results = list(pool.map(compare, cases))
    different = failed = 0
    for case, (differs, why) in zip(cases, results):
        print(f"{'CANNOT COMPARE' if why else 'DIFFERENCE' if differs else 'equal':<15}{case.name}")
        if differs or why:
            said = "\n".join(text.rstrip("\n") for text in (why, differs) if text)
            print(f"  {shlex.join(args_of(case))}\n  " + said.replace("\n", "\n  "))
        different += bool(differs)
        failed += bool(why)
    print(f"{len(cases)} cases in {time.monotonic() - started:.0f} s: {different} differ, {failed} "
          "could not be compared")
    return 2 if failed else 1 if different else 0


def run(main: Callable[[], int], inside: Callable[[str, dict, list[str]], dict]) -> None:
    """The whole of a script: its main() or, as result_of starts it, what its inside(folder, case,
    command) gives, with `lo` up."""
    try:
        if sys.argv[1:2] == ["--inside"]:
            folder, case, *command = sys.argv[2:]
            try:
                loopback()
                result = inside(folder, json.loads(case), command)
            except Failed as e:
                result = {"failed": str(e)}
            print(json.dumps(result), flush=True)
            code = 0
        else:
            code = main()
    except Exception:                             # (1 would say that they differ)
        traceback.print_exc()
        code = 2
    sys.exit(code)


# -- inside a namespace ----------------------------------------------------------------------------

def loopback() -> None:
    up = subprocess.run(["ip", "link", "set", "lo", "up"], capture_output=True, text=True)
    if up.returncode:
        raise Failed(f"ip link set lo up: {up.stderr.strip()}")


@contextlib.contextmanager
def simulator(folder: str, flags: list[str], *listens: tuple[str, int]) -> Iterator[str]:
    """A Rust simulator with those flags, once somebody listens at each of those ports ("tcp" or
    "udp", and its number): its journal. One that never does, or that ends by itself before it is
    done with, is Failed, with what it said."""
    journal, errors = os.path.join(folder, "journal"), os.path.join(folder, "simulator")

    def said() -> str:
        return open(errors, encoding="utf-8").read().strip()[-2000:]
    # (with --control, it ends when its standard input does)
    process = subprocess.Popen([RUST_SIM, *flags, "--journal", journal], stdin=subprocess.PIPE,
                               stdout=subprocess.DEVNULL, stderr=open(errors, "w"))
    try:
        late = time.monotonic() + PATIENCE
        while not all(listening(*port) for port in listens):
            if process.poll() is not None or time.monotonic() > late:
                raise Failed("the simulator does not listen: " + said())
            time.sleep(0.02)
        try:
            yield journal
        finally:                      # (before whatever else went wrong because of it)
            if process.poll() is not None:
                raise Failed("the simulator ended by itself: " + said())
    finally:
        process.kill()
        process.wait()


def listening(table: str, port: int) -> bool:
    return any(line.split()[1].endswith(f":{port:04X}") for line in
               open(f"/proc/net/{table}", encoding="ascii") if ":" in line.split()[1])


def serve(ip: str, port: int, answer: bytes | None,
          read: Callable = lambda client, peer: client.recv(65536)) -> list[float]:
    """A web that gives each connection that answer once it has asked, which `read` sees, and
    closes; with None, it never answers. When each one came, in a list that grows."""
    server, came = socket.create_server((ip, port)), []

    def accept():
        kept = []
        while True:
            client, peer = server.accept()
            came.append(time.monotonic())
            if answer is None:
                kept.append(client)
                continue
            with client, contextlib.suppress(OSError):           # (who goes away before its answer)
                read(client, peer)
                client.sendall(answer)
    threading.Thread(target=accept, daemon=True).start()
    return came


def start(command: list[str], data: str, env: dict[str, str]) -> subprocess.Popen:
    """A program, in English unless `env` says otherwise, with that Data folder ($XDG_DATA_HOME)
    and nothing of what this computer says to the program or of its languages."""
    kept = {k: v for k, v in os.environ.items() if not k.startswith(("AIROS_", "LC_", "LANG"))}
    return subprocess.Popen(
        command, cwd=ROOT, text=True, encoding="utf-8", stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        env={**kept, "AIROS_LANG": "en", "PYTHONUTF8": "1", "XDG_DATA_HOME": data, **env})


def finish(program: subprocess.Popen, data: str) -> dict:
    """Its exit code (none if it had to be killed) and what it wrote."""
    try:
        out, err = program.communicate(timeout=PATIENCE)
        code = program.returncode
    except subprocess.TimeoutExpired:
        program.kill()
        out, err = program.communicate()
        code = None
    return {"code": code, "out": out, "err": err.replace(data, "<data>")}
