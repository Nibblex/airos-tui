"""The Rust simulator's binary: where it is, when it was built and whether it is today's code. What
run.py, _common.py and compare_sims.py know of it is here. It imports nothing of the tests, so that
compare_sims.py can use it inside a network namespace too."""
from __future__ import annotations

import os
import re
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEBUG = os.path.join(ROOT, "rust", "target", "debug", "airos-tui-simulator")
BUILD = "cargo build -p airos-tui --bin airos-tui-simulator --locked, in rust/"


def path() -> str:
    """The binary that AIROS_SIM_BIN names (a relative one, from the current folder: never looked
    up in PATH) or the debug build of rust/."""
    return os.path.abspath(os.environ.get("AIROS_SIM_BIN") or DEBUG)


def described(binary: str) -> str:
    """Its path, and when it was built."""
    built = time.localtime(os.path.getmtime(binary))
    return f"{binary} (built {time.strftime('%Y-%m-%d %H:%M', built)})"


def sources(binary: str) -> list[str]:
    """The files that it was built from, as cargo lists them in the .d beside it or, if it has none
    (a copy), in the debug build's; none if there is no such list."""
    for listed in (f"{binary}.d", f"{DEBUG}.d"):
        try:
            with open(listed, encoding="utf-8") as f:
                text = f.read()
        except FileNotFoundError:
            continue
        # TARGET: SOURCE SOURCE… (a space inside a path, after a backslash)
        _, _, files = text.partition(": ")
        return [name.replace("\\ ", " ") for name in re.findall(r"(?:\\ |\S)+", files)]
    return []


def outdated(binary: str) -> str | None:
    """Why it is not known to be today's code: a source newer than it or gone, or no list of them;
    None if it is. Cargo does not build again for a newer Cargo.toml or Cargo.lock that says the
    same, so they are not looked at."""
    files = sources(binary)
    if not files:
        return f"nothing says what {binary} was built from: build it ({BUILD})"
    built = os.stat(binary).st_mtime_ns
    for name in files:
        try:
            newer = os.stat(name).st_mtime_ns > built
        except FileNotFoundError:
            return f"{binary} was built from {name}, which is gone: build it again ({BUILD})"
        if newer:
            return f"{binary} is older than {name}: build it again ({BUILD})"
    return None
