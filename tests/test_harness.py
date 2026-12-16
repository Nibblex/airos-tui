"""Tests of the tests' own harness: a battery says which simulator it proved, and it is red when
that is not so (E01-REQ-58 to 60). Each case is a suite of a few lines, or a battery of them, that
runs as a process in a folder of its own (AIROS_TEST_WORK/harness): copies of run.py, _common.py,
_paths.py and sim_rust.py, with this project's airos_tui and airos_simulator.

run.py's counting is checked with either simulator, as no suite of those batteries starts one; the
rest, what _common.py and sim_rust.py refuse, needs the Rust one (AIROS_SIM=rust). Ports: 19800 to
19819."""
import os
import re
import shutil
import subprocess
import sys
import time

from _common import (check, fails, HERE, PYTHON_SIM_KEPT, PYTHON_SIM_ONLY, ROOT, RUST_SIM, SIM_CMD,
                     WORK)
from run import HEAVY, SUITES

BOX = os.path.join(os.path.realpath(WORK), "harness")   # (the box runs in other folders)
NAME = "airos-tui-simulator"
MISSING = "skipped: missing qemu-arm-static"            # (as the QEMU suites say it)


def write(path, text, mode=0o644):
    """A file of the box; returns its path."""
    path = os.path.join(BOX, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    os.chmod(path, mode)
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
    for name in names or SUITES:
        write(f"tests/{name}.py", "from _common import check, python_sim_only\n"
              + bodies.get(name, f"check({name!r}, True)\n"))
    return run("run.py", *names, **sims)


def total(out):
    return next((line for line in out.splitlines() if line.startswith("total: ")), "")


def counting():
    built = "2026-01-02 03:04"
    fake = write(f"fake/{NAME}", "#!/bin/sh\nexit 3\n", 0o755)      # (nobody starts it)
    when = time.mktime(time.strptime(built, "%Y-%m-%d %H:%M"))
    os.utime(fake, (when, when))
    python = {"AIROS_SIM": "python"}
    rust = {"AIROS_SIM": "rust", "AIROS_SIM_BIN": os.path.join("fake", NAME)}

    whole = {name: f"print({MISSING!r})\nprint('FAILURES: none')\n" for name in HEAVY}
    for case in PYTHON_SIM_ONLY:
        if case != PYTHON_SIM_KEPT:             # (test_limits asks twice, once per version)
            whole[case.partition(":")[0]] = (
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

    print("=== run.py: other skips than those ===")
    for which, sims in (("the Python simulator", python), ("the Rust one", rust)):
        code, out = battery(sims, {"test_ui": "print('  SKIP test_ui: one more [just so]')\n"},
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
        for name in ("_common.py", "_paths.py", "run.py", "sim_rust.py"):
            os.makedirs(os.path.join(BOX, "tests"), exist_ok=True)
            shutil.copy(os.path.join(HERE, name), os.path.join(BOX, "tests"))
        for name in ("airos_simulator", "airos_tui"):
            os.symlink(os.path.join(ROOT, name), os.path.join(BOX, name))
        counting()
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
