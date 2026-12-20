"""Tests of the tests' own harness: a battery says which simulator it proved, and it is red when
that is not so (E01-REQ-58 to 60) and when it proved nothing (E01-REQ-75 to 77). Each case is a
suite of a few lines, or a battery of them, that runs as a process in a folder of its own
(AIROS_TEST_WORK/harness): copies of run.py, _common.py, sim_rust.py and what they import, with this
project's airos_tui and airos_simulator.

run.py is checked with either simulator, as no suite of those batteries starts one, and so are
rust/unit.sh, with a stand-in for rust-anything (E02-REQ-01, 02), and the four checks that run the
Rust program, with stand-ins for it and, where they run it, for its simulator that are not today's
code (E02-REQ-49.2, 52.1, 52.2); the rest, what _common.py and sim_rust.py refuse, needs the Rust
one (AIROS_SIM=rust).
Ports: 19800 to 19819."""
import os
import re
import shutil
import subprocess
import sys
import time

from compare_programs import difference, entries, MARGIN
from _common import (check, fails, HERE, PYTHON_SIM_KEPT, PYTHON_SIM_ONLY, ROOT, RUST_SIM, SIM_CMD,
                     WORK)
from run import HEAVY, SUITES

BOX = os.path.join(os.path.realpath(WORK), "harness")   # (the box runs in other folders)
NAME, PROGRAM = "airos-tui-simulator", "airos-tui"
# What runs PROGRAM: these comparisons, each with one of its cases, also run the Rust simulator
COMPARISONS = {"compare_programs.py": "by its web: airOS 8, --active-scan --json",
               "compare_journals.py": "airOS 8, over HTTP at the usual ports"}
PROGRAM_SUITES = ("test_neighbors_netns.py", "test_networks_netns.py")
PROGRAM_CHECKS = (*PROGRAM_SUITES, "compare_random.py", *COMPARISONS)
MISSING = "skipped: missing qemu-arm-static"            # (as the QEMU suites say it)
BUILT = "2026-01-02 03:04"                              # when the box's binaries were
PYTHON = {"AIROS_SIM": "python"}
# (a relative binary, with no list of its sources beside it: it has the debug build's)
RUST = {"AIROS_SIM": "rust", "AIROS_SIM_BIN": os.path.join("fake", NAME)}


def write(path, text, mode=0o644, when=None):
    """A file of the box, as old as `when` says, if it does; returns its path."""
    path = os.path.join(BOX, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    os.chmod(path, mode)
    if when:
        seconds = time.mktime(time.strptime(when, "%Y-%m-%d %H:%M"))
        os.utime(path, (seconds, seconds))
    return path


def run(script, *args, cwd=BOX, **env):
    """A script of the box's tests/, with this environment besides: (its exit code, its output)."""
    r = subprocess.run([sys.executable, os.path.join(BOX, "tests", script), *args], cwd=cwd,
                       env={**os.environ, "AIROS_TEST_WORK": os.path.join(BOX, "work"), **env},
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=600)
    return r.returncode, r.stdout


def flat(code, out):
    """What a failed check shows, in one line: a FAIL or a SKIP of the box is not this suite's."""
    return f"exit code {code}: " + " | ".join(line.strip() for line in out.splitlines())[-1500:]


# -- run.py: the simulator named and the skips counted --------------------------------------

def battery(sims, bodies, *names):
    """run.py with suites that only say OK, but for those in bodies (their code)."""
    for name in [name for name in names if name != "--e2e"] or SUITES:
        write(f"tests/{name}.py", "from _common import check, python_sim_only\n"
              + bodies.get(name, f"check({name!r}, True)\n"))
    return run("run.py", *names, **sims)


def total(out):
    return next((line for line in out.splitlines() if line.startswith("total: ")), "")


def binaries():
    """A debug build in the box, with the list of its sources as cargo writes it, and a copy of it
    elsewhere. Nobody starts them. Returns the copy, the debug build and its two sources."""
    fake, debug = (write(f"{where}/{NAME}", "#!/bin/sh\nexit 3\n", 0o755, BUILT)
                   for where in ("fake", "rust/target/debug"))
    sources = [write(f"rust/crates/{name}", "", when="2026-01-01 00:00")
               for name in ("sim/src/lib.rs", "a name/es.json")]
    listed = " ".join(path.replace(" ", "\\ ") for path in [f"{debug}:", *sources])
    write(f"rust/target/debug/{NAME}.d", listed + "\n")
    return fake, debug, sources


def counting():
    fake, _, _ = binaries()
    python, rust, built = PYTHON, RUST, BUILT

    whole = {name: f"print({MISSING!r})\nprint('FAILURES: none')\n" for name in HEAVY}
    for case in PYTHON_SIM_ONLY:
        if case != PYTHON_SIM_KEPT:             # (test_limits asks twice, once per version)
            whole[case.partition(":")[0]] = (
                "check('it ran', True)\n"
                f"for _ in range({2 if case.startswith('test_limits') else 1}):\n"
                f"    if python_sim_only({case!r}):\n        check({case!r}, True)\n")

    print("=== run.py: a whole battery ===")
    for which, sims, named, skipped in (
            ("the Python simulator", python, "the Python one", "0 cases skipped"),
            ("the Rust one", rust, f"the Rust one, {fake} (built {built})",
             "6 cases skipped (only the Python simulator serves them)")):
        code, out = battery(sims, whole)
        lines = out.splitlines()
        check(f"{which}: its first line names it", lines[:1] == [f"simulator: {named}"],
              flat(code, out))
        check(f"{which}: {skipped.partition(' (')[0]}, the QEMU suites apart, and it passes",
              code == 0 and re.match(rf"total: \d+ OK, 0 FAIL, {re.escape(skipped)}, "
                                     r"3 QEMU suites skipped  \(in ", total(out)), flat(code, out))
        check(f"{which}: each QEMU suite says what is missing",
              all(f"{name:<22} {MISSING}" in lines for name in HEAVY), flat(code, out))

    print("=== run.py: AIROS_TUI_BIN is not for its suites ===")
    code, out = battery({**python, "AIROS_TUI_BIN": fake}, {
        "test_ui": "import os\ncheck('not there', 'AIROS_TUI_BIN' not in os.environ)\n"},
        "test_ui", "test_radio")
    check("a battery with it exported: its suites do not have it", code == 0
          and "2 OK, 0 FAIL" in total(out), flat(code, out))

    print("=== run.py: other skips than those ===")
    for which, sims in (("the Python simulator", python), ("the Rust one", rust)):
        code, out = battery(sims, {"test_ui": "check('it ran', True)\n"
                                        "print('  SKIP test_ui: one more [just so]')\n"},
                            "test_ui", "test_radio")
        check(f"{which}, one more case skipped: it fails and says which", code == 1
              and "skipped, and it should not be: test_ui: one more" in out.splitlines()
              and "1 case skipped; failed: the cases skipped" in total(out), flat(code, out))
    app = next(case for case in PYTHON_SIM_ONLY if case.startswith("test_app:"))
    code, out = battery(rust, {}, "test_app", "test_radio")
    check("the Rust one, a case of its list that is not skipped: it fails and says which", code == 1
          and f"not skipped, and it should be: {app}" in out.splitlines()
          and "0 cases skipped; failed: the cases skipped" in total(out), flat(code, out))
    code, out = battery(rust, whole, "test_app", "test_radio")
    check("the Rust one, some suites only: the cases of those", code == 0
          and "1 case skipped (only the Python simulator serves them)  (in" in total(out),
          flat(code, out))


# -- run.py: what proves nothing is red ------------------------------------------------------

def red(what, expected, code, out, *said):
    """check() that a battery failed, with this in its total and these lines in its output."""
    lines = [line.strip() for line in out.splitlines()]
    check(what, code == 1 and total(out).partition("; failed: ")[2].startswith(f"{expected}  (in")
          and all(any(text in line for line in lines) for text in said), flat(code, out))


def groups(*bodies):
    """The box's e2e.py: a group of scenarios for each body (its code), then the closing check."""
    cases = "".join(f"if sys.argv[1] == 'g{n}':\n    {body}\n" for n, body in enumerate(bodies))
    write("tests/e2e/e2e.py", f"""import os, sys
if sys.argv[1:] == ["--list"]:
    print({chr(10).join(f"g{n}" for n in range(len(bodies)))!r})
    sys.exit(0)
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from _common import check, E2E_CLOSING
{cases}check(E2E_CLOSING, True)
""")


def nothing_proved():
    print("=== run.py: a FAIL is a failure, whatever the exit code ===")
    good = "check('it works', True)"
    for which, sims in (("the Python simulator", PYTHON), ("the Rust one", RUST)):
        code, out = battery(sims, {"test_ui": f"{good}\ncheck('it does not', False)\n"},
                            "test_ui", "test_radio")
        red(f"{which}, a suite with a FAIL and exit code 0: it fails and names it", "test_ui", code,
            out, "FAIL it does not")
    groups(good, f"{good}; check('it does not', False)")
    code, out = battery(PYTHON, {}, "test_radio", "--e2e")
    red("an e2e group with a FAIL and exit code 0: it fails and names it", "e2e-g1", code, out,
        "FAIL it does not")

    print("=== run.py: a suite or a group that checks nothing ===")
    for which, name, body in (
            ("a suite with no check", "test_ui", "print('FAILURES: none')\n"),
            ("a QEMU suite with no check that does not say why", "test_emu8",
             "print('FAILURES: none')\n"),
            ("a suite that says it is skipped and is no QEMU one", "test_ui",
             f"print({MISSING!r})\n")):
        code, out = battery(PYTHON, {name: body}, name, "test_radio")
        red(f"{which}: it fails and names it", name, code, out, "checked nothing")
    code, out = battery(PYTHON, {"test_emu8": f"print({MISSING!r})\n"}, "test_emu8", "test_radio")
    check("a QEMU suite that says what is missing: it passes", code == 0
          and "1 QEMU suite skipped  (in" in total(out), flat(code, out))
    groups(good, "pass")
    code, out = battery(PYTHON, {}, "test_radio", "--e2e")
    red("an e2e group with only its closing check: it fails and names it", "e2e-g1", code, out,
        "checked nothing")
    groups(good, good)
    code, out = battery(PYTHON, {}, "test_radio", "--e2e")
    check("two e2e groups that check something: it passes", code == 0
          and "5 OK, 0 FAIL" in total(out) and "2 groups of scenarios" in out, flat(code, out))
    groups()
    code, out = battery(PYTHON, {}, "test_radio", "--e2e")
    red("--e2e with no groups: it fails and says so", "e2e", code, out, "no groups of scenarios")

    print("=== run.py: a suite that is not in its list ===")
    path = write("tests/test_forgotten.py", f"from _common import check\n{good}\n")
    code, out = battery(PYTHON, {})
    red("a whole run: it fails and names it", "the list of suites", code, out,
        "not in SUITES, so it did not run: test_forgotten")
    code, out = battery(PYTHON, {}, "test_radio")
    check("a run of some suites: it passes", code == 0, flat(code, out))
    os.unlink(path)


def old_binary():
    print("=== run.py: a binary that is not today's code ===")
    fake, debug, (first, last) = binaries()
    named, unnamed = (RUST, fake), ({"AIROS_SIM": "rust", "AIROS_SIM_BIN": ""}, debug)
    build = "cargo build -p airos-tui --bin airos-tui-simulator"
    ran = os.path.join(BOX, "ran")
    body = {"test_radio": f"open({ran!r}, 'w').close()\ncheck('it works', True)\n"}

    def refused(what, sims, *said):
        code, out = battery(sims, body, "test_radio")
        check(f"{what}: an error that says so and how to build it, and no suite starts", code == 1
              and all(text in out for text in (*said, build)) and not os.path.exists(ran),
              flat(code, out))

    def runs(what, sims):
        code, out = battery(sims, body, "test_radio")
        check(f"{what}: it runs", code == 0 and os.path.exists(ran), flat(code, out))
        os.unlink(ran)

    for which, (sims, binary) in (("AIROS_SIM_BIN's", named), ("the debug build", unnamed)):
        runs(f"{which}, newer than its sources", sims)
        write(last, "", when="2026-01-02 03:05")
        refused(f"{which}, older than a source", sims, f"{binary} is older than {last}:")
        runs("  and the Python simulator, with that binary", {**sims, **PYTHON})
        write(last, "", when="2026-01-01 00:00")
        os.unlink(first)
        refused(f"{which}, with a source that is gone", sims, f"from {first}, which is gone")
        write(first, "", when="2026-01-01 00:00")
        for empty in (False, True):
            if empty:
                write(f"rust/target/debug/{NAME}.d", f"{debug}:\n")
            else:
                os.unlink(f"{debug}.d")
            refused(f"{which}, with {'an empty' if empty else 'no'} list of sources", sims,
                    f"nothing says what {binary} was built from")
        binaries()
    newer = write("fake/newer.rs", "")
    write(f"fake/{NAME}.d", f"{fake}: {newer}\n")
    refused("AIROS_SIM_BIN's, with a list of its own beside it: that one counts", RUST,
            f"{fake} is older than {newer}:")
    os.unlink(f"{fake}.d")


def old_program():
    print("=== what runs the Rust program: one, or its simulator, that is not today's code ===")
    ran = os.path.join(BOX, "ran")
    for script in PROGRAM_CHECKS:               # (a battery above put another suite in its place)
        shutil.copy(os.path.join(HERE, script), os.path.join(BOX, "tests"))
    _, _, (_, simulators) = binaries()
    built = {name: [write(f"{where}/{name}", f"#!/bin/sh\n: > '{ran}'\nexit 3\n", 0o755, BUILT)
                    for where in ("fake", "rust/target/debug")] for name in (PROGRAM, NAME)}
    programs = write("rust/airos-tui/src/main.rs", "", when="2026-01-01 00:00")
    write(f"rust/target/debug/{PROGRAM}.d", f"{built[PROGRAM][1]}: {programs}\n")

    def refused(what, name, binary, said):
        named = {"AIROS_TUI_BIN": built[PROGRAM][1], "AIROS_SIM_BIN": "",
                 "AIROS_TUI_BIN" if name == PROGRAM else "AIROS_SIM_BIN": binary}
        for script in PROGRAM_CHECKS if name == PROGRAM else COMPARISONS:
            code, out = run(script, **named)
            check(f"{script}, {what}: it fails, says so and how to build it, and starts nothing",
                  code == (1 if script in PROGRAM_SUITES else 2) and said in out
                  and f"cargo build -p airos-tui --bin {name} --locked" in out
                  and not os.path.exists(ran), flat(code, out))

    for name, source in ((PROGRAM, programs), (NAME, simulators)):
        for what, binary in zip((f"a copy of {name}", f"the debug build of {name}"), built[name]):
            write(source, "", when="2026-01-02 03:05")
            refused(f"{what} older than a source", name, binary,
                    f"{binary} is older than {source}:")
            os.unlink(source)
            refused(f"{what} with a source that is gone", name, binary,
                    f"from {source}, which is gone")
            write(source, "", when="2026-01-01 00:00")
            listed = f"{built[name][1]}.d"
            text = open(listed, encoding="utf-8").read()
            os.unlink(listed)
            refused(f"{what} with no list of sources", name, binary,
                    f"nothing says what {binary} was built from")
            write(listed, text)
        other = os.path.join(BOX, "fake", "other")
        refused("a binary that is not there", name, other, f"there is no {name} at {other}")
    for script, case in COMPARISONS.items():
        named = {"AIROS_TUI_BIN": built[PROGRAM][1], "AIROS_SIM_BIN": built[NAME][0]}
        code, out = run(script, case, **named)
        check(f"{script}, with both of today: the path of each and when it was built, first, and "
              "then it starts the simulator", os.path.exists(ran) and out.splitlines()[:2] == [
                  f"the Rust program: {built[PROGRAM][1]} (built {BUILT})",
                  f"its simulator: {built[NAME][0]} (built {BUILT})"], flat(code, out))
        os.unlink(ran)
        code, out = run(script, "no such case", **named)
        check(f"{script}, a case that there is not: an error", code == 2
              and "no case has that name" in out, flat(code, out))


# -- compare_programs.py: what is a difference -------------------------------------------------

def differences():
    print("=== compare_programs.py: each thing that differs, by itself ===")
    hint = "The active search (--active-scan) also finds antennas.\n"
    usage = "usage: airos-tui [-h] [--discover]\n                 [DEVICE]\n"
    wrong = "airos-tui: error: argument --ports: no ports\n"
    log = ("airos-tui --debug, 2026-12-18 10:00:00: secrets shown as ***\n\n"
           "10:00:00.123 GET http://10.0.0.1:80/ → 200 (0.01 s, 2 bytes)\n"
           "  > User-Agent: airos-tui/2.1.2\n  < Date: Fri, 18 Dec 2026 10:00:00 GMT\n  < hi\n\n"
           "10:00:01.000 GET http://10.0.0.1:80/ → TimeoutError: timed out (8.01 s)\n\n"
           "10:00:01.000 GET http://10.0.0.1:80/ → BadStatusLine: x (0.01 s)\n\n")
    tls = "10:00:01.000 GET https://10.0.0.1:443/ → TimeoutError: %s (8.01 s)\n\n"

    def result(uptime="00:10:00", as_json=600, code=0, out="", err="Looking for antennas.\n",
               log=""):
        return {"code": code, "err": err, "entries": entries(log),
                "out": f'10.0.0.1  {uptime}  web\n"uptime": {as_json},\n{out}'}

    theirs = result()
    for what, ours in (("the standard output", result(out="one more\n")),
                       ("the standard error", result(err="")),
                       ("the exit code", result(code=1)),
                       ("an uptime of the table, past the margin", result(uptime="00:15:01")),
                       ("an uptime of the JSON, past the margin", result(as_json=600 + MARGIN + 1)),
                       ("the hint, in the Rust's", result(err=theirs["err"] + hint)),
                       ("a usage, in the Rust's", result(err=usage + theirs["err"]))):
        check(f"{what}: a difference", difference(theirs, ours))
    check("the hint, in the Python's: a difference",
          difference(result(err=theirs["err"] + hint), theirs))
    check("the usage, in the Python's, with nothing wrong under it: a difference",
          difference(result(err=usage + theirs["err"]), theirs))
    for what, old, new in (("an answer", "→ 200", "→ 404"), ("the size of an answer", "2 bytes",
                                                             "3 bytes"),
                           ("what was asked", ":80/ → 200", ":80/x → 200"),
                           ("a header", "User-Agent", "Agent"), ("a body", "< hi", "< ho"),
                           ("an answer that failed", "200 (0.01 s, 2 bytes)", "no route (0.01 s)"),
                           ("no answer in time, told in other words", "TimeoutError: timed out",
                            "no answer"),
                           ("a line more", "  < hi\n", "  < hi\n  < hi\n")):
        ours = log.replace(old, new, 1)
        check(f"debug.log, {what}: a difference", ours != log
              and difference(result(log=log), result(log=ours)))
    for what, python, ours in (
            ("nothing", theirs, result()),
            ("the uptimes, within the margin", theirs, result("00:15:00", 600 - MARGIN)),
            ("the usage above what is wrong, in the Python's alone", result(err=usage + wrong),
             result(err=wrong)),
            *((f"debug.log, no answer over HTTPS in the words of Python's _ssl: {said}",
               result(log=tls % said), result(log=tls % "timed out"))
              for said in ("_ssl.c:1130: The handshake operation timed out",
                           "The read operation timed out")),
            ("debug.log, but for its times, the version and the words of a failure",
             result(log=log),
             result(log=log.replace("10:00:0", "11:22:3").replace("2.1.2", "0.0.0").replace(
                 "0.01 s", "0.52 s").replace("BadStatusLine: x", "unexpected end of file")))):
        said = difference(python, ours)
        check(f"{what}: no difference", said is None, str(said))


# -- rust/unit.sh: rust-anything on one unit -------------------------------------------------

def one_unit():
    print("=== rust/unit.sh: a target folder per unit, and it stops at the first failure ===")
    log = os.path.join(BOX, "called")
    script = write("rust/unit.sh", open(os.path.join(ROOT, "rust", "unit.sh"),
                                        encoding="utf-8").read())
    write("bin/rust-anything", f"""#!/bin/sh
echo "$* | $CARGO_TARGET_DIR | $(pwd)" >> '{log}'
[ "$1" != fails ]
""", 0o755)
    for name in ("core-one", "sim-two"):
        write(f"rust/units/{name}/rust-anything.json", "{}")
    env = {**os.environ, "CARGO_TARGET_DIR": os.path.join(BOX, "shared"),
           "PATH": os.pathsep.join([os.path.join(BOX, "bin"), os.environ["PATH"]])}

    def unit(*args):
        """unit.sh with those arguments, from another folder: (its exit code, its output, what
        rust-anything was called with)."""
        r = subprocess.run(["sh", script, *args], cwd=os.path.join(BOX, "bin"), env=env,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=60)
        calls = open(log, encoding="utf-8").read().splitlines() if os.path.exists(log) else []
        if calls:
            os.unlink(log)
        return r.returncode, r.stdout, calls

    def call(command, name):
        return f"{command} rust/units/{name} | {BOX}/rust/units/{name}/target | {BOX}"

    for name, commands in (("core-one", ("build", "diff", "gate")), ("sim-two", ("diff",))):
        code, out, calls = unit(name, *commands)
        check(f"{name}, {' '.join(commands)}: in that order, from the repository's root, with the "
              "unit's own target folder", code == 0
              and calls == [call(command, name) for command in commands],
              f"{flat(code, out)} {calls}")
    code, out, calls = unit("core-one", "build", "fails", "gate")
    check("a command fails: an error, and the next one never starts", code != 0
          and calls == [call("build", "core-one"), call("fails", "core-one")],
          f"{flat(code, out)} {calls}")
    for what, args, said in (("a unit that is not there", ("core-other", "build"), "core-other"),
                             ("no command", ("core-one",), "usage:")):
        code, out, calls = unit(*args)
        check(f"{what}: an error that says so, and nothing starts", code != 0 and said in out
              and not calls, f"{flat(code, out)} {calls}")


# -- _common.py and sim_rust.py: what a suite is refused ------------------------------------

def mini(body, **kw):
    """A suite of a few lines, as any other: (its exit code, its output)."""
    write("tests/test_mini.py", f"""import contextlib, io, subprocess, sys
from _common import check, fails, PYTHON_SIM_KEPT, python_sim, SIM_CMD, stop_process, suite
T, S, XDG = suite("mini")
{body}
print("FAILURES:", fails or "none")
sys.exit(1 if fails else 0)
""")
    return run("test_mini.py", **kw)


def failed(out):
    return re.findall(r"^  FAIL (.*)$", out, re.M)


def passes(name, body, n, **kw):
    """check() that a suite with that body passes, with its n checks."""
    code, out = mini(body, **kw)
    check(name, code == 0 and not failed(out) and len(re.findall(r"^  OK ", out, re.M)) == n,
          flat(code, out))


def wrong_simulator():
    print("=== AIROS_SIM=rust: the Python simulator does not start ===")
    code, out = mini("""
import airos_simulator as A
said = []
for start in (A.make_server, A.server.make_server, A.cli.make_server):
    try:
        start(8, 19800)
    except (OSError, RuntimeError) as e:
        said.append(type(e))
for start in (A.main, A.cli.main):
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
        try:
            start(["--airos", "6", "--fw-update", "v8.7.20"])      # (which would end by itself)
        except (SystemExit, RuntimeError) as e:
            said.append(type(e))
print("all refused:", said == [RuntimeError] * 5)
""")
    starts = [f"with AIROS_SIM=rust, nothing calls the Python simulator's {name}"
              for name in ("make_server",) * 3 + ("main",) * 2]
    check("its make_server and main are refused wherever they are, with a FAIL, and the suite that "
          "catches the error fails", code == 1 and "all refused: True" in out
          and failed(out) == starts, flat(code, out))
    passes("a suite's simulator is the Rust one, and the case kept for the Python one has it", """
check("the Rust one", S.__name__ == "sim_rust")
srv = python_sim(PYTHON_SIM_KEPT).make_server(8, 19801)
check("the Python one", type(srv.dev).__module__ == "airos_simulator.device")
srv.server_close()
""", 2)
    case = next(case for case in PYTHON_SIM_ONLY if case.startswith("test_limits:"))
    code, out = mini(f"python_sim({case!r}).make_server(8, 19811).server_close()")
    check("any other case of PYTHON_SIM_ONLY is an error", code == 1
          and f"only PYTHON_SIM_KEPT has the Python simulator: {case}" in out, flat(code, out))


def relative_binary():
    print("=== AIROS_SIM_BIN, a relative one ===")
    here = os.path.join(BOX, "here")
    os.makedirs(here)
    os.symlink(SIM_CMD[0], os.path.join(here, NAME))
    env = {"AIROS_SIM_BIN": NAME,              # (in PATH, counting()'s, which only ends)
           "PATH": os.pathsep.join([os.path.join(BOX, "fake"), os.environ["PATH"]])}
    start = f"""
S.make_server(8, 19802).shutdown()
check("it starts", SIM_CMD == [{os.path.join(here, NAME)!r}])
"""
    passes("the current folder's one runs, not the one in PATH", start, 1, cwd=here, **env)
    code, out = mini(start, **env)
    check("it is not in the current folder: an error, though there is one in PATH", code == 1
          and f"no simulator binary at {os.path.join(BOX, NAME)}:" in out, flat(code, out))


def dead_simulator():
    print("=== a simulator that ends by itself ===")
    after = """
srv = S.make_server(8, 19803)
check("it answers", srv.dev.version == 8)
srv._proc.kill()
"""
    dead = [f"the Rust simulator at 127.0.0.1:{port} ended by itself [exit code -9]"
            for port in (19803, 19804)]
    code, out = mini(after)
    check("killed after the suite's last request: a FAIL with its exit code, and the suite fails",
          code == 1 and failed(out) == dead[:1], flat(code, out))
    code, out = run("run.py", "test_mini", AIROS_SIM="rust")
    check("  and run.py says so", code == 1 and f"    FAIL {dead[0]}" in out.splitlines()
          and "1 OK, 1 FAIL, 0 cases skipped; failed: test_mini" in total(out), flat(code, out))
    code, out = mini("""
srv = S.make_server(8, 19804)
srv._proc.kill()
for use in (lambda: srv.dev.version, srv.shutdown):
    try:
        use()
    except RuntimeError as e:
        check("an error", "exit code: -9" in str(e))
""")
    check("noticed by requests whose errors the suite catches: the same", code == 1
          and out.count("  OK   an error") == 2 and failed(out) == dead[1:], flat(code, out))
    code, out = mini("""
srv = S.make_server(8, 19810)
srv._proc.kill()
srv._proc.wait()
other = S.make_server(6, 19810)
try:
    print("taken for it:", srv.dev.version)
except RuntimeError:
    check("an error", other.dev.version == 6)
""")
    check("with another one at its port since: its answers are not taken for those of the one that "
          "ended", code == 1 and "  OK   an error" in out and failed(out) == [
              "the Rust simulator at 127.0.0.1:19810 ended by itself [exit code -9]"],
          flat(code, out))
    passes("one that the suite stopped, or that still runs at its end, is no failure", """
stopped, running = S.make_server(8, 19805), S.make_server(6, 19806)
stopped.shutdown()
stopped.server_close()
check("both", (stopped.dev.version, running.dev.version) == (8, 6))
""", 1)
    code, out = mini("""
for sign, wait in (("kill", False), ("terminate", True), (None, False)):
    proc = subprocess.Popen([*SIM_CMD, "--port", "19812"], stdout=subprocess.DEVNULL)
    if sign:
        getattr(proc, sign)()
    if wait:
        proc.wait()
    stop_process(proc)
""")
    check("one started as a process: a FAIL with its exit code if it had ended, or was ending, "
          "when the suite stops it; nothing if not", code == 1 and failed(out) == [
              f"the simulator started as a process ended by itself [exit code {n}]"
              for n in (-9, -15)] and "  OK " not in out, flat(code, out))


def copies():
    print("=== what would change a copy, and not the simulator ===")
    passes("a session is read only, however it is reached; it is read, compared and given back as "
           "before", """
srv = S.make_server(8, 19807)
T.AirOS("http://127.0.0.1:19807", "ubnt", "ubnt").connect()
d = srv.dev
sid = next(iter(d.sessions))
was = {"csrf": d.sessions[sid]["csrf"]}
for how, session in (("[]", d.sessions[sid]), ("get()", d.sessions.get(sid)),
                     ("values()", next(iter(d.sessions.values()))),
                     ("items()", next(iter(d.sessions.items()))[1])):
    try:
        session["csrf"] = "x"
        error = None
    except TypeError as e:
        error = e
    check(how, error is not None)
check("read and compared", len(was["csrf"]) == 32 and d.sessions[sid] == was
      and was == d.sessions[sid] and d.sessions == {sid: was} and list(d.sessions) == [sid])
d.sessions = {"other": d.sessions[sid]}
check("given back", d.sessions == {"other": was})
""", 6)
    passes("a table changed, emptied or given another value: an error at the next start, which "
           "names it; none once put back", """
def start():
    try:
        S.make_server(8, 19808).shutdown()
    except RuntimeError as e:
        return str(e)

check("none changed", start() is None)
session, aps = dict(S.PPPOE_SESSION), S.SURVEY_APS
S.PPPOE_SESSION["dns2"] = ""
check("changed", "PPPOE_SESSION" in (start() or ""))
S.PPPOE_SESSION.update(session)
check("put back", start() is None)
was = list(aps)
S.SURVEY_APS.clear()
check("emptied", "SURVEY_APS" in (start() or ""))
aps.extend(was)
check("put back", start() is None)
S.SURVEY_APS = []
check("another value", "SURVEY_APS" in (start() or ""))
S.SURVEY_APS = aps
check("put back", start() is None)
""", 7)
    passes("a key of BOARD changed: the simulator gets it", """
S.BOARD[8]["board.name"] = "Another antenna"
check("its board", S.make_server(8, 19809).dev.board["board.name"] == "Another antenna")
""", 1)


if __name__ == "__main__":
    shutil.rmtree(BOX, ignore_errors=True)             # (of a run cut half way)
    try:
        for name in ("_apart.py", "_binary.py", "_common.py", "_paths.py", "run.py", "sim_rust.py",
                     "tls_front.py"):
            os.makedirs(os.path.join(BOX, "tests"), exist_ok=True)
            shutil.copy(os.path.join(HERE, name), os.path.join(BOX, "tests"))
        for name in ("airos_simulator", "airos_tui"):
            os.symlink(os.path.join(ROOT, name), os.path.join(BOX, name))
        counting()
        nothing_proved()
        old_binary()
        old_program()
        differences()
        one_unit()
        if RUST_SIM:
            os.environ["AIROS_SIM_BIN"] = SIM_CMD[0]   # (absolute: the box has another folder)
            wrong_simulator()
            relative_binary()
            dead_simulator()
            copies()
        else:
            print("(what a suite is refused with the Rust simulator: with AIROS_SIM=rust)")
    finally:
        shutil.rmtree(BOX, ignore_errors=True)
    print("FAILURES:", fails if fails else "none")
    sys.exit(1 if fails else 0)
