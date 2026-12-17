"""Captures cli.json, the golden command lines of airos-tui-simulator, from the Python one.

    python3 rust/crates/airos-tui-sim/tests/golden/capture.py [--check]

Run it with Python 3.15.3 (the version the goldens record; Python 3.12's argparse words its
choices differently). With --check it writes nothing: it exits with 1, naming the cases, when
cli.json is not what it would capture (airos_simulator/cli.py has changed since), and with 2 on
another Python than the one cli.json records. CI runs it.

"defaults" is what the Python's parser gives with no argument: the help tells some of them, as text
of its own, so a default could change and every case stay as it was.

Each case runs airos_simulator.cli.main in a process of its own, with argparse's prog
"airos-tui-simulator", its output on pipes (no colors, no terminal width) and only the environment
the case gives. The Rust binary's own flags (--journal, --control, --bind, --sim-passwords) are
added to the parser as C1 places them, after --seed, with their texts from the Rust catalog, so that
the usage and the help are the ones the Rust binary must print. A case that would start the
simulator fails the capture.
"""
import argparse
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", ".."))
CATALOG = os.path.join(ROOT, "rust", "crates", "airos-tui-catalog", "locales", "es.json")
OUT = os.path.join(HERE, "cli.json")

RUNNER = r'''
import argparse, json, sys
root, catalog = sys.argv[1], sys.argv[2]
args = sys.argv[3:]
sys.path.insert(0, root)
sys.argv[0] = "airos-tui-simulator"
from airos_simulator import cli, i18n
RUST = json.load(open(catalog, encoding="utf-8"))

def tr(message):
    return RUST.get(message, message) if i18n._catalog else message

parse_args = argparse.ArgumentParser.parse_args

def with_rust_flags(self, args=None, namespace=None):
    if args == ["DEFAULTS"]:                       # (no case: the Python's own flags alone)
        print(json.dumps(vars(parse_args(self, []))))
        raise SystemExit
    self.add_argument("--journal", metavar=tr("FILE"), help=tr(
        "write the journal of the requests to FILE: a line of JSON each (for the tests)"))
    self.add_argument("--control", action="store_true",
                      help=tr("answer the control API of the tests under /__sim/"))
    self.add_argument("--bind", metavar="127.0.0.X", help=tr(
        "the address of its first listener, within 127.0.0.0/8 (for the tests; default "
        "127.0.0.1)"))
    self.add_argument("--sim-passwords", metavar=tr("FILE"), help=tr(
        "a file that the simulators of one test process share: the hash of each password "
        "they make, and the password"))
    return parse_args(self, args, namespace)

argparse.ArgumentParser.parse_args = with_rust_flags

def started(*args, **kwargs):
    raise SystemExit("STARTED")

cli.make_server = started
cli.main(args)
'''

ERRORS = [["--airos", "7"], ["--port", "x"], ["--mode", "foo"], ["--foo"], ["--a"], ["--port"],
          ["--mgmt-ip", "10.0.0.1"]]
CASES = (
    [(args, {}) for args in (["--help"], ["-h"], ["--lang", "es", "--help"], ["--lang=es", "-h"])]
    + [(args, {}) for args in ERRORS]
    + [(["--lang", lang] + args, {}) for lang in ("en", "es") for args in ERRORS]
    + [(args, {}) for args in (
        ["--mode", "brdge"], ["--lang", "esp"], ["--lang", "fr"],
        ["--lang", "es", "--mode", "rooter"],
        ["--advanced=1"], ["-v=1"], ["-vx"], ["-vh"], ["-hv"], ["-v", "--unknown", "1"],
        ["--restart", "abc"], ["--restart", "1e"], ["--test-time", "1.5"], ["--emergency", "7"],
        ["--emergency", "x"], ["--airos", "6", "--fw-update", "v8.7.20"], ["--fw-update", "8.7"],
        ["--fw-update="], ["--lang", "es", "--fw-update", "x"],
        ["--lan", "es", "--mgmt-ip", "10.0.0.1"],
        ["--lang", "es", "--lang", "en", "--mgmt-ip", "x"],
        ["--lang", "en", "--lang", "es", "--mgmt-ip", "x"], ["--s"], ["--p", "1"], ["--he"],
        ["--h"], ["--port", "-5", "--foo"], ["--", "--port"], ["x"], ["--port", "8080", "extra"],
        ["--user", "-x"], ["--user", "-5", "--foo"], ["-"], ["--port=8080=9"],
        ["--port", " 80 ", "--bogus"], ["--mode=router", "--mode", "x"], ["--bogus", "--help"],
        ["--help", "--bogus"], ["--mgmt-ip", "127.0.0.5", "--fw-update", "x"],
        ["--airos", "6", "--mgmt-ip", "10.1.1.1"], ["--airos", "99999999999999999999999"],
        ["--port", "\u0661\u0662x"], ["--restart", "\u0661_0", "--x"], ["--journal"],
        ["--control=1"], ["--bind"], ["--sim-passwords"], ["--unknown", "1"],
        ["--seed"], ["--seed", "x"], ["--lang", "en", "--seed", "x"],
        ["--lang", "es", "--seed", "x"], ["--lang", "es", "--seed"], ["--seed", "1.5"],
        ["--seed="], ["--seed", "-5", "--x"],
        ["--seed", "99999999999999999999999", "--x"], ["--se", "1", "--x"],
        ["--mgmt-ip", "", "--x"],
        ["--sim", "x", "--x"], ["-x"], ["--lang"], ["--lang="], ["-vv", "--x=1"],
        ["--fw-update", " OFFLINE ", "--airos", "6"])]
    + [(["--help"], {"AIROS_LANG": "es"}), (["--port"], {"AIROS_LANG": "es"}),
       (["--airos", "9"], {"LANG": "es_AR.UTF-8"}),
       (["--foo"], {"AIROS_LANG": "en", "LANG": "es"}),
       (["--foo"], {"AIROS_LANG": "", "LC_ALL": "es-MX"}), (["--foo"], {"LC_MESSAGES": "fr_FR"}),
       (["--help"], {"COLUMNS": "40"}), (["--help"], {"COLUMNS": "120"}),
       (["--help"], {"COLUMNS": None}),
       (["--help"], {"COLUMNS": "abc"}), (["--foo"], {"COLUMNS": "10"}),
       (["--lang", "es", "--help"], {"COLUMNS": "60"}), (["--help"], {"COLUMNS": "0"})])


def run(args, env):
    environ = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "COLUMNS": "80"}
    environ.update(env)
    environ = {k: v for k, v in environ.items() if v is not None}
    r = subprocess.run([sys.executable, "-I", "-c", RUNNER, ROOT, CATALOG, *args],
                       capture_output=True, text=True, env=environ, timeout=60)
    if "STARTED" in r.stderr:
        sys.exit(f"capture: {args} would start the simulator")
    return {"args": args, "env": {k: v for k, v in environ.items() if k != "PATH"},
            "code": r.returncode, "stdout": r.stdout, "stderr": r.stderr}


def captured():
    defaults = json.loads(run(["DEFAULTS"], {})["stdout"])
    return {"python": sys.version.split()[0], "defaults": defaults,
            "cases": [run(args, env) for args, env in CASES]}


def check():
    """cli.json against what it would be now: the exit code."""
    with open(OUT, encoding="utf-8") as f:
        golden = json.load(f)
    if golden["python"] != sys.version.split()[0]:
        print(f"{OUT} is Python {golden['python']}'s, and this is {sys.version.split()[0]}")
        return 2
    now = captured()
    wrong = [f"--{name.replace('_', '-')}: the default is {now['defaults'].get(name)!r}, and the "
             f"golden one {golden['defaults'].get(name)!r}"
             for name in {**golden["defaults"], **now["defaults"]}
             if golden["defaults"].get(name, ...) != now["defaults"].get(name, ...)]
    for old, new in zip(golden["cases"], now["cases"]):
        parts = [part for part in old if old[part] != new[part]]
        if parts:
            wrong.append(f"{new['args']} {new['env']}: another {', '.join(parts)}")
    if len(golden["cases"]) != len(now["cases"]):
        wrong.append(f"{len(golden['cases'])} cases, and {len(now['cases'])} now")
    for line in wrong:
        print(line)
    print(f"{len(now['cases'])} cases and {len(now['defaults'])} defaults: "
          + (f"{len(wrong)} differ from {OUT}; capture them again, and bring the Rust simulator to "
             "them" if wrong else "as the goldens"))
    return 1 if wrong else 0


def main():
    ap = argparse.ArgumentParser(description="Capture cli.json from the Python simulator.")
    ap.add_argument("--check", action="store_true",
                    help="write nothing: exit with 1 if cli.json is not what it would capture")
    if ap.parse_args().check:
        return check()
    golden = captured()
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(json.dumps(golden, indent=1, ensure_ascii=False) + "\n")
    print(f"{len(golden['cases'])} cases from Python {golden['python']} in {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
