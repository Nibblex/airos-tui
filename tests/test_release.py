"""Tests of what a release of the Rust programs is checked with: its tag and its binaries
(check_release.py; E02-REQ-57, 58), the manifests of rust/ (E02-REQ-55.2, 61), the version that
README.md and the notes name (E02-REQ-64, 65) and bench.py's `--only start,size`, which measures it
(E02-REQ-62, 63). They need no build of rust/: the binaries
are made here, byte by byte, in a folder of their own (AIROS_TEST_WORK/release)."""
import os
import platform
import re
import shutil
import struct
import subprocess
import sys

from _common import check, fails, HERE, ROOT, WORK
from check_release import PROGRAM, SIMULATOR, version

BOX = os.path.join(os.path.realpath(WORK), "release")
BENCH = os.path.join(HERE, "bench", "bench.py")
RUST = os.path.join(ROOT, "rust")
RIGHT = version()
# What AD-20 says of the release build, and nothing else
PROFILE = {"opt-level": '"s"', "lto": '"fat"', "codegen-units": "1", "strip": "true",
           "panic": '"unwind"'}


def flat(code, out):
    """What a failed check shows, in one line."""
    return f"exit code {code}: " + " | ".join(line.strip() for line in out.splitlines())[-1500:]


def run(*command, cwd=None, **env):
    """A Python script: (its exit code, its output)."""
    r = subprocess.run([sys.executable, *command], cwd=cwd, env={**os.environ, **env}, text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
    return r.returncode, r.stdout


# -- binaries made by hand -------------------------------------------------------------------

def code_aarch64(size, status):
    """write(1, what follows this code, size), and exit_group(status)."""
    def mov(register, value):
        return 0xD2800000 | value << 5 | register
    adr, svc = 0x10000000 | (28 >> 2) << 5 | 1, 0xD4000001      # (x1: 28 bytes after itself)
    return struct.pack("<8I", mov(0, 1), adr, mov(2, size), mov(8, 64), svc,
                       mov(0, status), mov(8, 94), svc)


def code_x86_64(size, status):
    """The same."""
    return (b"\xb8" + struct.pack("<I", 1) + b"\xbf" + struct.pack("<I", 1)
            + b"\x48\x8d\x35" + struct.pack("<I", 19)           # (rsi: 19 bytes after itself)
            + b"\xba" + struct.pack("<I", size) + b"\x0f\x05"
            + b"\xb8" + struct.pack("<I", 231) + b"\xbf" + struct.pack("<I", status) + b"\x0f\x05")


MACHINES = {"aarch64": (183, code_aarch64), "x86_64": (62, code_x86_64)}


def elf(says, status=0, holds="", loader="", machine=None, arch=None):
    """A static binary that prints that and ends with that status, whatever its arguments, and that
    holds another text besides. With a loader, a dynamic one. `machine` is the number of another
    architecture."""
    number, code = MACHINES[arch or platform.machine()]
    says, loader = says.encode(), loader.encode() + b"\0" if loader else b""
    headers = 2 if loader else 1
    start = 64 + 56 * headers
    code = code(len(says), status)
    body = code + says + loader + holds.encode()
    base, whole = 0x400000, start + len(body)
    where = start + len(code) + len(says)                       # (the loader's name)
    return b"".join((
        b"\x7fELF\x02\x01\x01".ljust(16, b"\0"),
        struct.pack("<HHIQQQIHHHHHH", 2, number if machine is None else machine, 1, base + start,
                    64, 0, 0, 64, 56, headers, 0, 0, 0),
        struct.pack("<IIQQQQQQ", 3, 4, where, base + where, base + where, len(loader), len(loader),
                    1) if loader else b"",
        struct.pack("<IIQQQQQQ", 1, 5, 0, base, base, whole, whole, 0x10000),
        body))


def put(name, data):
    path = os.path.join(BOX, name)
    with open(path, "wb") as f:
        f.write(data)
    os.chmod(path, 0o755)
    return path


# -- check_release.py ------------------------------------------------------------------------

def tags():
    print("=== the tag (E02-REQ-57) ===")
    script = os.path.join(HERE, "check_release.py")
    code, out = run(script, "tag", f"rust-v{RIGHT}")
    check("the version of rust/airos-tui/Cargo.toml: exit code 0", code == 0, flat(code, out))
    for what, tag in (("another version", "rust-v0.0.1"), ("no version", "rust-v"),
                      ("the Python's", f"v{RIGHT}"),
                      ("something after it", f"rust-v{RIGHT}-rc1")):
        code, out = run(script, "tag", tag)
        check(f"{what}, {tag}: exit code 1, with both", code == 1
              and repr(tag) in out and repr(f"rust-v{RIGHT}") in out, flat(code, out))


def binaries():
    print("=== the binaries (E02-REQ-58, 58.1) ===")
    says, usage = f"{PROGRAM} {RIGHT}\n", "usage\n"
    static, home = "it is not static: it needs /no/such/loader", "it has the home of a person: "
    stops = "it does not run: "
    good = {PROGRAM: elf(says), SIMULATOR: elf(usage)}
    # What each case puts in the place of the good ones, and every reason that it must give
    for what, files, expected in (
            ("both right", {}, []),
            ("built by GitHub", {PROGRAM: elf(says, holds="/home/runner/.cargo/x.rs"),
                                 SIMULATOR: elf(usage, holds="/home/runner/work/x.rs")}, []),
            ("a dynamic one", {PROGRAM: elf(says, loader="/no/such/loader")},
             [(PROGRAM, static), (PROGRAM, stops)]),
            ("another version", {PROGRAM: elf(f"{PROGRAM} 0.0.1\n")},
             [(PROGRAM, f"--version says '{PROGRAM} 0.0.1\\n', not '{PROGRAM} {RIGHT}\\n'")]),
            ("one of another architecture", {PROGRAM: elf(says, machine=0)}, [(PROGRAM, stops)]),
            ("one whose --version fails", {PROGRAM: elf(says, 3)},
             [(PROGRAM, "--version ends with 3, not 0")]),
            ("one that is cut", {SIMULATOR: elf(usage)[:70]},
             [(SIMULATOR, "its ELF headers are cut"), (SIMULATOR, stops)]),
            ("a script", {PROGRAM: f"#!/bin/sh\necho {PROGRAM} {RIGHT}\n".encode()},
             [(PROGRAM, "it is no ELF binary of 64 bits")]),
            ("a person's home", {PROGRAM: elf(says, holds="/home/runner/x /home/somebody/x.rs")},
             [(PROGRAM, f"{home}/home/somebody")]),
            ("  and in the simulator, with another letter than ASCII's",
             {SIMULATOR: elf(usage, holds="/home/ñandú/x.rs")},
             [(SIMULATOR, f"{home}/home/ñandú")]),
            ("a simulator whose --help ends with another status", {SIMULATOR: elf(usage, 2)},
             [(SIMULATOR, "--help ends with 2, not 0")]),
            ("one that is not there", {SIMULATOR: None}, [(SIMULATOR, "it cannot be read: ")]),
            ("all of it at once",
             {PROGRAM: elf("other\n", 1, "/home/a/x /home/b/x"),
              SIMULATOR: elf(usage, 1, "/home/a/x", "/no/such/loader")},
             [(PROGRAM, f"{home}/home/a, /home/b"), (PROGRAM, "--version ends with 1, not 0"),
              (PROGRAM, "--version says 'other\\n'"), (SIMULATOR, static),
              (SIMULATOR, f"{home}/home/a"), (SIMULATOR, stops)])):
        for name, data in {**good, **files}.items():
            if data is None:
                os.unlink(os.path.join(BOX, name))
            else:
                put(name, data)
        code, out = run(os.path.join(HERE, "check_release.py"), "binaries", BOX)
        told = [line for line in out.splitlines() if not line.endswith(f": right for {RIGHT}")]
        check(f"{what}: exit code {1 if expected else 0}"
              + (", with the file and every reason, and no other" if expected else ""),
              code == (1 if expected else 0) and len(told) == len(expected)
              and all(line.startswith(f"{os.path.join(BOX, name)}: {why}")
                      for line, (name, why) in zip(told, expected)), flat(code, out))


# -- the manifests ---------------------------------------------------------------------------

def tables(path):
    """What a Cargo.toml has in each table, as written: one `key = value` a line is all that is read
    here (tomllib is of Python 3.11)."""
    found, table = {}, ""
    for line in open(path, encoding="utf-8").read().splitlines():
        if line.startswith("["):
            table = line.strip("[] ")
            found.setdefault(table, {})
        elif re.match(r"[\w.-]+ = ", line):
            key, _, value = line.partition(" = ")
            found.setdefault(table, {})[key] = value
    return found


def manifests():
    print("=== every Cargo.toml of rust/ (E02-REQ-55.2, 61) ===")
    found = {}
    for folder, folders, files in os.walk(RUST):
        folders[:] = [name for name in folders if name != "target"]
        if "Cargo.toml" in files:
            found[os.path.relpath(folder, RUST)] = tables(os.path.join(folder, "Cargo.toml"))
    release = {table: values for table, values in found["."].items()
               if table.startswith("profile.release")}
    check("the release build is AD-20's: its five values, and no other",
          release == {"profile.release": PROFILE}, str(release))
    packages = {folder: here["package"] for folder, here in found.items() if "package" in here}
    check("(the program's package is found, and some of crates/ and of units/)",
          {PROGRAM, "crates", "units"} <= {folder.split(os.sep)[0] for folder in packages},
          str(sorted(packages)))
    public = sorted(folder for folder, package in packages.items()
                    if package.get("publish") != "false")
    check("none can go to crates.io: publish = false in each", not public, ", ".join(public))


# -- README.md and the notes -----------------------------------------------------------------

def documents():
    print("=== README.md and the release's notes (E02-REQ-64, 65) ===")
    for name in ("README.md", "rust/release-notes.md"):
        text = open(os.path.join(ROOT, name), encoding="utf-8").read()
        named = set(re.findall(r"rust-v(\d(?:[\w.-]*\w)?)", text))
        check(f"{name} names rust-v{RIGHT}, and no other version", named == {RIGHT}, str(named))
    marks = re.findall(r"\*\*(TO \w+) before publishing\*\*", text)
    check("the notes have their marks for both measures, and for their date and computer",
          marks == ["TO MEASURE", "TO MEASURE", "TO WRITE"], str(marks))


# -- bench.py --only -------------------------------------------------------------------------

# bench.py, with each program that it starts and each connection that it makes written in a file
SPY = """import runpy, sys
seen = open(sys.argv[1], "w", encoding="utf-8")
def spy(event, args):
    if event in ("subprocess.Popen", "socket.connect"):
        print(event, args[1], file=seen, flush=True)
sys.addaudithook(spy)
del sys.argv[:2]
runpy.run_path(sys.argv[0], run_name="__main__")
"""


def bench():
    print("=== bench.py --only (E02-REQ-62, 63, 63.1) ===")
    program = put("airos-tui-measured", elf(f"{PROGRAM} {RIGHT}\n"))
    seen, empty = os.path.join(BOX, "seen"), os.path.join(BOX, "empty")
    os.makedirs(empty)

    def measured(*args, cwd=None):
        """bench.py where there is no tmux and no simulator: its exit code, its output and what it
        starts or connects to."""
        code, out = run("-c", SPY, seen, BENCH, *args, cwd=cwd, PATH=empty, AIROS_SIM="rust",
                        AIROS_SIM_BIN=os.path.join(empty, SIMULATOR))
        return code, out, open(seen, encoding="utf-8").read().splitlines()

    size = rf"Size \(OKR-4\): 0\.0 MB \({re.escape(program)}\)\n"
    start = r"Start \(OKR-1\): --version in \d+ ms \(median of 20; min \d+\)\n"
    runs = [f"subprocess.Popen {[program, '--version']}"] * 23      # (3 of them, to warm up)
    for words, lines, started in (("start,size", size + start, runs), ("start", start, runs),
                                  ("size", size, [])):
        code, out, did = measured("--only", words, "--program", program)
        check(f"--only {words}, with no tmux and no simulator there: that and nothing else, and "
              f"{'only the binary, with --version, is' if started else 'nothing is'} started",
              code == 0 and re.fullmatch(lines, out) and did == started,
              f"{flat(code, out)} {did[:3]}")
    code, out, did = measured("--only", "start,size", "--program", "./airos-tui-measured", cwd=BOX)
    check("a relative path, from another folder: both, of that binary", code == 0
          and re.fullmatch(size + start, out) and did == runs, f"{flat(code, out)} {did[:3]}")
    code, out, _ = measured("--only", "start", "--program", put("fails", elf("", 3)))
    check("a binary whose --version ends with 3: an exit code that is not 0, and no Start",
          code != 0 and "Start" not in out, flat(code, out))
    plain, missing = put("plain", elf(f"{PROGRAM} {RIGHT}\n")), os.path.join(BOX, "nothing")
    os.chmod(plain, 0o644)
    for what, path in (("is not there", missing), ("is not executable", plain)):
        for words in ("start", "size", "start,size"):
            code, out, did = measured("--only", words, "--program", path)
            check(f"--only {words}, a program that {what}: exit code 2, it says so, and nothing is "
                  "started", code == 2 and f"{path} is not there, or cannot be run" in out
                  and not did, f"{flat(code, out)} {did[:3]}")
    for what, *args in (("another word", "--only", "start,memory", "--program", program),
                        ("no word", "--only", "", "--program", program),
                        ("a size, and the program is no binary", "--only", "start,size")):
        code, out, did = measured(*args)
        check(f"{what}: exit code 2, it says so, and nothing is started", code == 2
              and "bench.py: error: " in out and "--only" in out and not did,
              f"{flat(code, out)} {did[:3]}")


if __name__ == "__main__":
    shutil.rmtree(BOX, ignore_errors=True)             # (of a run cut half way)
    os.makedirs(BOX)
    try:
        tags()
        binaries()
        manifests()
        documents()
        bench()
    finally:
        shutil.rmtree(BOX, ignore_errors=True)
    print("FAILURES:", fails if fails else "none")
    sys.exit(1 if fails else 0)
