"""What compare_programs.py, compare_journals.py and compare_random.py share: how they run a program
apart, and how they say what came of it.

Apart is in a network namespace of its own (unshare -rn), with only 127.0.0.0/8, so nothing leaves
this computer (INV-3), and with a Data folder of its own and, but for compare_random.py, a Rust
simulator. The script starts itself again there (result_of, and then its inside(), by run), since
what listens beside a program, the simulator and the small webs of serve(), must be in its namespace
too. A program with screens has a tmux of its own there (Terminal). It imports nothing of the tests
but _binary.py."""
from __future__ import annotations

import argparse
import contextlib
import json
import os
import shlex
import shutil
import signal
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
LIMIT = 3 * PATIENCE + 120            # and all that is run in a namespace, whatever it waits for
WINDOW = (98, 30)                     # a uConsole's, in columns and rows


class Failed(Exception):
    """Why a program could not be run as its case asks."""


# -- outside ---------------------------------------------------------------------------------------

RUNNING: set[subprocess.Popen] = set()        # what result_of started, and has not ended
stopped = threading.Event()                   # by Ctrl+C or a SIGTERM


def result_of(script: str, case: dict, command: list[str]) -> dict:
    """What came of a program in a namespace of its own, where that script's inside() runs it with
    what its case asks for around it; or {"failed": why}."""
    with tempfile.TemporaryDirectory(prefix="airos-tui-apart-") as folder:
        # (-E -s, and not -I, which would not find this module beside the script)
        process = subprocess.Popen(
            ["unshare", "-rn", sys.executable, "-E", "-s", os.path.abspath(script), "--inside",
             folder, json.dumps(case), *command],
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        RUNNING.add(process)
        try:
            if stopped.is_set():               # (as the others are ended: it may ignore a SIGTERM)
                process.kill()
            try:
                out, err = process.communicate(timeout=LIMIT)
            except subprocess.TimeoutExpired:
                process.terminate()            # (it ends what it started: run)
                try:
                    process.communicate(timeout=PATIENCE)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.communicate()
                return {"failed": f"it did not end in {LIMIT} s"}
        finally:
            RUNNING.discard(process)
    try:
        return json.loads(out)
    except ValueError:
        return {"failed": err.strip()[-2000:] or f"its namespace ended with {process.returncode}"}


def ends(_signal: int, _frame: object) -> None:
    """Ctrl+C or a SIGTERM, only the first one: what was started ends too, and what each of those
    started, since each one gets a SIGTERM and goes out through its `finally`s."""
    stopped.set()                  # (before them: what starts now ignores them too, until its run)
    for number in (signal.SIGINT, signal.SIGTERM):
        signal.signal(number, signal.SIG_IGN)
    for process in list(RUNNING):
        process.terminate()
    raise KeyboardInterrupt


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


def verdict(cases: list, args_of: Callable, compare: Callable,
            alone: Callable = lambda case: False) -> int:
    """Compares every case, all at the same time but those that go `alone`, one after another once
    the others are done, and says what came of each one. `compare` gives what differs in a case, if
    something does, and why it could not be compared, if it could not. The exit code: 0, no
    difference; 1, a difference; 2, one that could not be compared, whatever the others gave."""
    started = time.monotonic()
    together = [i for i, case in enumerate(cases) if not alone(case)]
    found = {}
    if together:
        with ThreadPoolExecutor(len(together)) as pool:
            found = dict(zip(together, pool.map(compare, (cases[i] for i in together))))
    results = [found[i] if i in found else compare(case) for i, case in enumerate(cases)]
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
    command) gives, with `lo` up. Ctrl+C and a SIGTERM leave nothing behind, and end it with 130."""
    try:
        for number in (signal.SIGINT, signal.SIGTERM):
            signal.signal(number, ends)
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
    except KeyboardInterrupt:
        code = 130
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


def environment(data: str, env: dict[str, str]) -> dict[str, str]:
    """That of a program, in English unless `env` says otherwise, with that Data folder
    ($XDG_DATA_HOME) and nothing of what this computer says to the program or of its languages."""
    kept = {k: v for k, v in os.environ.items() if not k.startswith(("AIROS_", "LC_", "LANG"))}
    return {**kept, "AIROS_LANG": "en", "PYTHONUTF8": "1", "XDG_DATA_HOME": data, **env}


def start(command: list[str], data: str, env: dict[str, str]) -> subprocess.Popen:
    """A program, with no terminal."""
    return subprocess.Popen(
        command, cwd=ROOT, text=True, encoding="utf-8", stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=environment(data, env))


def finish(program: subprocess.Popen, data: str) -> dict:
    """Its exit code (none if it had to be killed) and what it wrote. Whatever cuts this, as Ctrl+C
    does, ends it too."""
    try:
        out, err = program.communicate(timeout=PATIENCE)
        code = program.returncode
    except subprocess.TimeoutExpired:
        program.kill()
        out, err = program.communicate()
        code = None
    finally:
        program.kill()                 # (nothing, for one that ended)
        program.wait()
    return {"code": code, "out": out, "err": err.replace(data, "<data>")}


class Terminal:
    """A program in a tmux of its own, in a window of WINDOW: its server, its socket and its
    configuration are the case's folder's. It is a context: at its end nothing of it is left, also
    with a program that does not end."""

    def __init__(self, folder: str, command: list[str], data: str, env: dict[str, str]):
        self.over, self.configuration = (os.path.join(folder, name) for name in ("over", "tmux"))
        with open(self.configuration, "w", encoding="utf-8") as f:
            f.write("set -g remain-on-exit on\n")       # (its last screen, once it ended)
        # (tmux asks for a UTF-8 locale, and ncurses waits this long, in ms, for what follows Esc)
        self.env = {**environment(data, env), "TMUX_TMPDIR": folder, "LC_ALL": "C.UTF-8",
                    "ESCDELAY": "50"}
        for name in ("TMUX", "COLORTERM"):
            self.env.pop(name, None)
        self.command, self.group, self.last = command, 0, ""

    def __enter__(self) -> Terminal:
        ending = 'over=$1; shift; "$@"; echo "$?" >"$over"'
        columns, rows = map(str, WINDOW)
        try:
            self.group = int(self.tmux(
                "new-session", "-d", "-P", "-F", "#{pane_pid}", "-x", columns, "-y", rows,
                shlex.join(["sh", "-c", ending, "sh", self.over, *self.command])))
        except BaseException:
            self.__exit__()
            raise
        return self

    def __exit__(self, *_what) -> None:
        with contextlib.suppress(Failed):                # (there may be no server any more)
            self.tmux("kill-server")
        late = time.monotonic() + 5
        with contextlib.suppress(ProcessLookupError):    # (all of the program's have ended)
            while self.group and time.monotonic() < late:
                os.killpg(self.group, 0)
                time.sleep(0.02)
            if self.group:
                os.killpg(self.group, signal.SIGKILL)

    def tmux(self, *args: str) -> str:
        try:
            r = subprocess.run(["tmux", "-L", "airos-tui", "-f", self.configuration, *args],
                               cwd=ROOT, env=self.env, stdin=subprocess.DEVNULL, text=True,
                               encoding="utf-8", capture_output=True, timeout=PATIENCE)
        except subprocess.TimeoutExpired as e:
            raise Failed(f"tmux {args[0]} did not answer in {PATIENCE} s") from e
        if r.returncode:
            raise Failed(f"tmux {args[0]}: {r.stderr.strip()}")
        return r.stdout

    def screen(self) -> str:
        self.last = self.tmux("capture-pane", "-p").rstrip()
        return self.last

    def ended(self) -> int | None:
        """The program's exit code, once it ended."""
        with contextlib.suppress(FileNotFoundError):
            said = open(self.over, encoding="ascii").read()
            return int(said) if said.endswith("\n") else None

    def waits(self, text: str | None) -> None:
        """Until its screen shows that text and is still; or, with none, until the program ends."""
        late, before = time.monotonic() + PATIENCE, None
        while True:
            code, screen = self.ended(), self.screen()
            if text is None:
                if code is not None:
                    return
            elif code is not None:
                raise Failed(f"it ended with {code}, and {text!r} did not come. {self.shown()}")
            elif text in screen and screen == before:
                return
            if time.monotonic() > late:
                what = "it did not end" if text is None else f"{text!r} did not come"
                raise Failed(f"{what} in {PATIENCE} s. {self.shown()}")
            before = screen
            time.sleep(0.05)

    def shown(self) -> str:
        return f"Its screen:\n{self.last}"

    def types(self, keys: list[str]) -> None:
        """Each of those: `=text`, a text as it is typed; `?text`, until its screen shows it; and
        any other, a key by tmux's name."""
        for key in keys:
            if key.startswith("?"):
                self.waits(key[1:])
                continue
            typed = ["-l", "--", key[1:]] if key.startswith("=") else [key]
            self.tmux("send-keys", *typed)
            time.sleep(0.1)            # (what follows Esc at once would be one key with it)
