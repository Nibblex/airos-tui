"""The two Rust binaries, the simulator and the program: where each one is, when it was built and
whether it is today's code. What run.py, _common.py, compare_sims.py, compare_programs.py,
compare_journals.py and compare_random.py know of them is here. It imports nothing of the tests, so
that the four last can use it inside a network namespace too."""
from __future__ import annotations

import os
import re
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SIMULATOR, PROGRAM = "airos-tui-simulator", "airos-tui"
NAMED_BY = {SIMULATOR: "AIROS_SIM_BIN", PROGRAM: "AIROS_TUI_BIN"}


def debug(name: str) -> str:
    """The debug build of rust/."""
    return os.path.join(ROOT, "rust", "target", "debug", name)


def build(name: str) -> str:
    """How to build it."""
    return f"cargo build -p airos-tui --bin {name} --locked, in rust/"


def path(name: str = SIMULATOR) -> str:
    """The binary that its variable of NAMED_BY names (a relative one, from the current folder:
    never looked up in PATH) or the debug build of rust/."""
    return os.path.abspath(os.environ.get(NAMED_BY[name]) or debug(name))


def missing(name: str) -> str | None:
    """Why path() cannot run, if it cannot."""
    binary = path(name)
    if os.path.isfile(binary) and os.access(binary, os.X_OK):
        return None
    return f"there is no {name} at {binary}: build it ({build(name)})"


def described(binary: str) -> str:
    """Its path, and when it was built."""
    built = time.localtime(os.path.getmtime(binary))
    return f"{binary} (built {time.strftime('%Y-%m-%d %H:%M', built)})"


def sources(binary: str, name: str = SIMULATOR) -> list[str]:
    """The files that it was built from, as cargo lists them in the .d beside it or, if it has none
    (a copy), in the debug build's; none if there is no such list."""
    for listed in (f"{binary}.d", f"{debug(name)}.d"):
        try:
            with open(listed, encoding="utf-8") as f:
                text = f.read()
        except FileNotFoundError:
            continue
        # TARGET: SOURCE SOURCE… (a space inside a path, after a backslash)
        _, _, files = text.partition(": ")
        return [name.replace("\\ ", " ") for name in re.findall(r"(?:\\ |\S)+", files)]
    return []


def outdated(binary: str, name: str = SIMULATOR) -> str | None:
    """Why it is not known to be today's code: a source newer than it or gone, or no list of them;
    None if it is. Cargo does not build again for a newer Cargo.toml or Cargo.lock that says the
    same, so they are not looked at."""
    files, how = sources(binary, name), build(name)
    if not files:
        return f"nothing says what {binary} was built from: build it ({how})"
    built = os.stat(binary).st_mtime_ns
    for source in files:
        try:
            newer = os.stat(source).st_mtime_ns > built
        except FileNotFoundError:
            return f"{binary} was built from {source}, which is gone: build it again ({how})"
        if newer:
            return f"{binary} is older than {source}: build it again ({how})"
    return None
