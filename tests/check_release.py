#!/usr/bin/env python3
"""Check a 0.x of the Rust programs, as .github/workflows/release-rust.yml does (E02-REQ-57, 58).

usage: python3 tests/check_release.py tag TAG
       python3 tests/check_release.py binaries FOLDER

tag: TAG must be `rust-v` and the version of rust/airos-tui/Cargo.toml.

binaries: FOLDER must hold airos-tui and airos-tui-simulator, as cargo leaves them. Each one must be
static, by its ELF headers: it names no interpreter, so it needs no library of the computer (INV-6).
It must hold no path of a person's home (INV-4); the one of GitHub's runners, which build the
releases, is nobody's. `airos-tui --version` must say that version, and `airos-tui-simulator --help`
must end with 0. It runs both, so they must be of this computer's architecture.

Exit code: 0, all is right; 1, something is not: every reason is told, each with its file.
"""
from __future__ import annotations

import argparse
import os
import re
import struct
import subprocess
import sys

import _binary
from _binary import PROGRAM, SIMULATOR

MANIFEST = os.path.join("rust", PROGRAM, "Cargo.toml")
OPTIONS = {PROGRAM: "--version", SIMULATOR: "--help"}       # what each one is run with
INTERPRETER = 3                       # PT_INTERP: the header that names a dynamic one's loader
HOME = re.compile(rb"/home/[^/\0\s]{1,32}")
RUNNER = b"/home/runner"              # GitHub's
PATIENCE = 30                         # seconds that each one has to end


def version() -> str:
    """The one of the package airos-tui: the first of its manifest (tomllib is of Python 3.11)."""
    with open(os.path.join(_binary.ROOT, MANIFEST), encoding="utf-8") as f:
        found = re.search(r'^version = "(.+)"$', f.read(), re.M)
    if not found:
        sys.exit(f"{MANIFEST} has no version")
    return found[1]


def not_static(data: bytes) -> str | None:
    """Why a file is no static binary of 64 bits, as those of both architectures are."""
    if data[:6] != b"\x7fELF\x02\x01":
        return "it is no ELF binary of 64 bits"
    try:
        table, = struct.unpack_from("<Q", data, 32)
        size, count = struct.unpack_from("<HH", data, 54)
        for n in range(count):
            kind, _, start, _, _, length = struct.unpack_from("<IIQQQQ", data, table + n * size)
            if kind == INTERPRETER:
                loader = data[start:start + length].rstrip(b"\0").decode(errors="replace")
                return f"it is not static: it needs {loader}"
    except struct.error:
        return "its ELF headers are cut"
    return None


def ended(binary: str, option: str) -> tuple[str | None, str | None]:
    """What is wrong with how the binary ends with that option, and what it prints, if it runs."""
    try:
        r = subprocess.run([binary, option], stdin=subprocess.DEVNULL, capture_output=True,
                           text=True, errors="replace", timeout=PATIENCE)
    except OSError as e:
        return f"it does not run: {e.strerror}", None
    except subprocess.TimeoutExpired:
        return f"{option} does not end in {PATIENCE} s", None
    return (f"{option} ends with {r.returncode}, not 0" if r.returncode else None), r.stdout


def reasons(binary: str, name: str, right: str) -> list[str]:
    """Everything that is wrong with one of the two."""
    try:
        with open(binary, "rb") as f:
            data = f.read()
    except OSError as e:
        return [f"it cannot be read: {e.strerror}"]
    homes = sorted(set(HOME.findall(data)) - {RUNNER})
    option = OPTIONS[name]
    end, out = ended(binary, option)
    says = f"{name} {right}\n"
    return [why for why in (
        not_static(data),
        homes and f"it has the home of a person: {b', '.join(homes).decode(errors='replace')}",
        end,
        name == PROGRAM and out is not None and out != says
        and f"{option} says {out!r}, not {says!r}") if why]


def check_tag(tag: str) -> int:
    right = f"rust-v{version()}"
    if tag != right:
        print(f"the tag is {tag!r}, not {right!r}, the version of {MANIFEST}")
        return 1
    print(f"{tag} is the version of {MANIFEST}")
    return 0


def check_binaries(folder: str) -> int:
    right, bad = version(), False
    for name in OPTIONS:
        binary = os.path.abspath(os.path.join(folder, name))
        wrong = reasons(binary, name, right)
        for why in wrong or [f"right for {right}"]:
            print(f"{binary}: {why}")
        bad = bad or bool(wrong)
    return 1 if bad else 0


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    what = p.add_subparsers(dest="what", required=True)
    what.add_parser("tag", help="a release's tag").add_argument("tag")
    what.add_parser("binaries", help="what cargo built").add_argument("folder")
    a = p.parse_args()
    return check_tag(a.tag) if a.what == "tag" else check_binaries(a.folder)


if __name__ == "__main__":
    sys.exit(main())
