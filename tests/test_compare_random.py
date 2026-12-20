"""Tests of the random comparison of both programs (compare_random.py; E02-REQ-68.1 to 70, 75.1):
what it lets pass and what it does not, on results written by hand; its seeds; and the script
itself, with the Python program in both places, with copies of it that differ in one thing in the
Rust one's, and with stand-ins, in a folder of its own (AIROS_TEST_WORK/random). Whatever opens a
socket runs in a network namespace of its own (unshare -rn; INV-3)."""
import contextlib
import os
import re
import shlex
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import compare_random as C
from _common import check, fails, HERE, PACKAGE, ROOT, WORK
from compare_programs import entries, TIMES

BOX = os.path.join(os.path.realpath(WORK), "random")
PYTHON = shlex.join([sys.executable, "-m", "airos_tui"])
NAMES = ("the Python one", "the Rust one")


def flat(text):
    """What a failed check shows, in one line."""
    return " | ".join(line.strip() for line in str(text).splitlines())[-1500:]


# -- results written by hand -----------------------------------------------------------------------

LOG = """airos-tui --debug, 2026-12-19 10:00:00: passwords shown as ***

10:00:00.123 GET http://127.0.0.1:80/ → 200 (0.01 s, 2 bytes)
  > User-Agent: airos-tui/2.1.2
  < hi

10:00:00.200 GET http://127.0.0.2:80/ → BadStatusLine: SSH-2.0-x
 (0.01 s)

"""


def result(code=0, out="a list\n", err="Looking.\n", log=LOG, sent=None, left=3, strict=False):
    return {"code": code, "out": out, "err": err, "left": left,
            "log": sorted(re.split(r"^(?=\(time\) )", entries(log, TIMES if strict else C.LOG),
                                   flags=re.M)),
            "sent": {"127.0.0.1:80": ["GET / HTTP/1.1"]} if sent is None else sent}


def same(theirs, ours, first=None, strict=False):
    return C.difference(theirs, ours, first, strict, NAMES) is None


def by_hand():
    print("=== what differs, by itself ===")
    moved = LOG.replace("10:00:0", "11:22:3").replace("2.1.2", "0.1.0").replace("0.01 s", "0.52 s")
    words = LOG.replace("BadStatusLine: SSH-2.0-x\n", "BadStatusLine('SSH-2.0-x\\n')")
    for strict in (False, True):
        how = "two builds of the Rust one" if strict else "the Python one and the Rust one"
        base = result(strict=strict)
        check(f"{how}: the same: no difference", same(base, result(strict=strict), strict=strict))
        check(f"{how}: the times and the version of debug.log: no difference",
              same(base, result(log=moved, strict=strict), strict=strict))
        for what, ours in (
                ("the exit code", result(code=1, strict=strict)),
                ("standard output", result(out="another list\n", strict=strict)),
                ("standard error", result(err="", strict=strict)),
                ("debug.log", result(log=LOG.replace("→ 200", "→ 404"), strict=strict)),
                ("what was sent", result(sent={"127.0.0.1:80": []}, strict=strict)),
                ("what was sent", result(sent={}, strict=strict))):
            for pair in ((base, ours), (ours, base)):
                said = C.difference(*pair, None, strict, NAMES) or ""
                check(f"{how}: {what}: a difference, with both values", said.startswith(
                    f"{what}:\n  the Python one: ") and "\n  the Rust one: " in said
                    and said.count("the Rust one") == 1, flat(said))
        check(f"{how}: the words of a request that failed: " + ("a" if strict else "no")
              + " difference", same(base, result(log=words, strict=strict), strict=strict)
              is not strict)
    first, second = LOG.index("10:00:00.123"), LOG.index("10:00:00.200")
    swapped = LOG[:first] + LOG[second:] + LOG[first:second]
    check("the order of the log's entries, which many threads write, does not count",
          swapped != LOG and same(result(), result(log=swapped)))
    log = C.sent([("127.0.0.1:80", "GET / HTTP/1.1\r\nUser-Agent: airos-tui/2.1.2\r\n\r\n"),
                  *[("127.0.0.2:10001", "01")] * 2, ("127.0.0.2:10001", "02"),
                  *[("127.0.0.1:80", "x")] * 2])
    check("what was sent: without the version, and equal datagrams in a row as one, not requests",
          log == {"127.0.0.1:80": ["GET / HTTP/1.1\r\nUser-Agent: airos-tui/(version)\r\n\r\n", "x",
                                   "x"], "127.0.0.2:10001": ["01", "02"]}, str(log))


USAGE = "usage: airos-tui [-h]\n                 [DEVICE]\n"
WRONG = "airos-tui: error: "


def wrong_lines():
    print("=== a command line that both refuse ===")

    def refusal(err, usage="", **more):
        return result(**{"code": 2, "out": "", "err": usage + err, "log": "", "sent": {}, "left": 0,
                         **more})
    unknown, es = WRONG + "unrecognized arguments: ", WRONG + "argumentos no reconocidos: "
    choice = WRONG + "argument --lang: invalid choice: "
    choice_es = WRONG + "argumento --lang: opción no válida: "
    flag = "ignored explicit argument "
    # (the start of a line, what the Python's parser says of it, and the Rust)
    for start, theirs, ours in (
            (["--nope"], f"{unknown}--nope\n", f"{unknown}--nope\n"),
            (["--nope=1"], f"{unknown}--nope=1\n", f"{unknown}--nope\n"),
            (["--", "a", "--nope=1"], f"{unknown}--nope=1\n", f"{unknown}--nope=1\n"),
            (["--json=1"], f"{WRONG}argument --json: {flag}'1'\n", f"{unknown}--json=1\n"),
            (["--json=1"], f"{WRONG}argumento --json: {flag}'1'\n", f"{es}--json=1\n"),
            (["--discover="], f"{WRONG}argument --discover: {flag}''\n", f"{unknown}--discover=\n"),
            (["-h=x"], f"{WRONG}argument -h/--help: {flag}'x'\n", f"{unknown}-h=x\n"),
            (["--help=x"], f"{WRONG}argument -h/--help: {flag}'x'\n", f"{unknown}--help=x\n"),
            (["--lang", "fr"], f"{choice}'fr' (choose from 'en', 'es')\n",
             f"{choice}'fr' (choose from en, es)\n"),
            (["--lang", "e"], f"{choice}'e', maybe you meant 'es'? (choose from 'en', 'es')\n",
             f"{choice}'e' (choose from en, es)\n"),
            (["--lang", "ES"], f"{choice_es}'ES' (elige entre 'en', 'es')\n",
             f"{choice_es}'ES' (elige entre en, es)\n")):
        said = C.rust_words(USAGE + theirs, start)
        check(f"{start}: in the Rust's words", said == ours, said)
        python, its = refusal(theirs, USAGE), (start, USAGE + theirs)
        check(f"{start}: no difference with that error, and one with another",
              same(python, refusal(ours), its) and not same(python, refusal(ours + "x"), its))
    # (--nope --ports x, of which the Python says the second thing)
    first, second = f"{unknown}--nope\n", f"{WRONG}argument --ports: no ports\n"
    python, its = refusal(second, USAGE), (["--nope"], USAGE + first)
    check("a line with two things wrong: no difference with the first one",
          same(python, refusal(first), its))
    said = C.difference(python, refusal(second), its, False, NAMES) or ""
    check("a difference with the second one, though the Python says that of the whole line: it "
          "tells the start that is wrong, and both errors", said == (
              f"standard error:\n  the Python one, of ['--nope'] alone: {first!r}\n"
              f"  the Rust one: {second!r}"), flat(said))
    check("and with an error that is of neither, or none", not any(
        same(python, refusal(err), its) for err in (f"{unknown}--other\n", "", "Looking.\n")))
    for what, more in (("another exit code", {"code": 1}), ("something on standard output",
                                                            {"out": "x"}), ("something sent",
                                                                            {"left": 1})):
        check(f"the same error with {what}, in either one: a difference", not any((
            same(python, refusal(first, **more), its),
            same(refusal(second, USAGE, **more), refusal(first), its))))
    said = C.difference(refusal(first, USAGE), refusal(first, left=1), None, False, NAMES) or ""
    check("the very same error, after something was sent that no web heard: a difference",
          said == "what left:\n  the Python one: 0\n  the Rust one: 1", flat(said))
    check("what the Python does not refuse in its parser has no other error", not same(
        refusal("10.0.0.0/8 has 16777216 addresses\n"), refusal(first), its))
    check("two builds of the Rust one: another error is a difference",
          not same(refusal(second), refusal(first), strict=True))

    args = ["--ports", "x", "--json", "--", "--ports", "a"]
    starts = C.starts(args)
    check("the starts of a line, from the shortest to the whole of it: an option goes with its "
          "value, and after a -- there are none",
          starts == [args[:n] for n in (2, 3, 4, 5, 6)], str(starts))


def seeds():
    sys.path.insert(0, ROOT)
    from airos_tui.device.discovery import ACTIVE_PORTS, parse_ports
    print("=== the seeds ===")
    check("a seed is the same case each time",
          all(C.case_of(kind, 7) == C.case_of(kind, 7) for kind in C.KINDS))
    lines = [C.case_of("cli", seed).args for seed in range(3000)]
    listens, searches, unlike = [], [], []
    for args in lines:
        # (what is an option or DEVICE before any --, without the options' values)
        own, rest = [], iter(args)
        for arg in rest:
            if arg == "--":
                # (DEVICE before it, and not just before it)
                if any(one == "-" or one[:1] != "-" for one in own[:-1]):
                    unlike.append(args)
                break
            own.append(arg)
            if arg in C.VALUED:
                next(rest)
        listens.append(any(arg.partition("=")[0] == "--listen" for arg in args))
        searches.append(any(arg in C.SEARCHES for arg in own))
        unlike += [args for arg in own if arg in ("-hx", "--=x") or re.match(r"-\.?\d", arg)]
        unlike += [args for arg in args if re.search(r"[\uff10-\uff19]\.", arg)]
    check("every command line has a --listen, and its search before any --",
          all(listens) and all(searches), str([args for args, has, search in zip(
              lines, listens, searches) if not (has and search)][:3]))
    check("and nothing that both do not do alike: -hx, --=x, -5, a host in full-width digits, a -- "
          "that an option separates from DEVICE", not unlike, str(unlike[:3]))
    nets = {ip for kind in ("web", "udp", "both") for seed in range(60)
            for case in [C.case_of(kind, seed)]
            for ip in [*case.antennas, *(ip for ip, _ in case.webs)]}
    check("what is around a search is in 127.0.0.0/29", nets and all(
        re.fullmatch(r"127\.0\.0\.[1-6]", ip) for ip in nets), str(nets))
    ports = set(ACTIVE_PORTS)
    for text in C.PORTS:
        with contextlib.suppress(ValueError):
            ports.update(parse_ports(text))
    check("a command line's search is heard at the usual ports and those of every right --ports",
          {port for _, port in C.case_of("cli", 0).webs} == ports, str(ports))


# -- the script ------------------------------------------------------------------------------------

def script(*args):
    """Its exit code and its output."""
    env = {k: v for k, v in os.environ.items() if k != "AIROS_TUI_BIN"}
    r = subprocess.run([sys.executable, os.path.join(HERE, "compare_random.py"), *args], env=env,
                       text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=900)
    return r.returncode, r.stdout


def changed(name, module, old, new):
    """A command that runs a copy of the Python program with that change."""
    copy = os.path.join(BOX, name, "airos_tui")
    shutil.copytree(PACKAGE, copy, ignore=shutil.ignore_patterns("__pycache__"))
    path = os.path.join(copy, module)
    with open(path, encoding="utf-8") as f:
        text = f.read()
    check(f"(the copy has another {name})", text.count(old) == 1)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text.replace(old, new))
    return shlex.join([sys.executable, copy])


def stand_in(text):
    """A command that runs that in the shell, with the arguments of the program."""
    return shlex.join(["sh", "-c", text, "sh"])


def whole():
    print("=== the script, with the Python program ===")
    links = os.path.join(BOX, "links")
    no_time = stand_in(f'exec {PYTHON} "$@" --timeout 0')
    header = changed("header", os.path.join("device", "discovery.py"), '"Accept": "*/*"',
                     '"Accept": "text/html"')
    port = changed("port", os.path.join("device", "discovery.py"), "ACTIVE_PORTS = (443, 80)",
                   "ACTIVE_PORTS = (443, 81)")
    # (the first command line with nothing odd that searches actively, at the usual ports)
    plain = {*C.SEARCHES, "--target", "127.0.0.9", "--timeout", "--listen", "0", "--json"}
    asks = next(seed for seed in range(5000) for args in [C.case_of("cli", seed).args]
                if set(args) <= plain and "--active-scan" in args and args.count("127.0.0.9") == 1)
    title = changed("title", os.path.join("device", "discovery.py"), 'tr("Uptime")', '"Up"')
    seed = ("--kind", "web", "--seed", "5", "--count", "1")
    runs = {
        "equal": ("--rust", PYTHON, "--rust", PYTHON, "--count", "8"),
        "header": ("--rust", header, "--kind", "web", "--count", "4"),
        "port": ("--rust", port, "--kind", "cli", "--seed", str(asks), "--count", "1"),
        "title": ("--rust", PYTHON, "--rust", title, "--kind", "udp", "--count", "4"),
        "no time": ("--rust", no_time, "--rust", no_time, "--kind", "udp", "--count", "2"),
        "links": (*("--rust", stand_in(f"ip -br addr >> {shlex.quote(links)}")) * 2, *seed),
        "missing": ("--rust", os.path.join(BOX, "nothing"), *seed),
        "three": (*("--rust", PYTHON) * 3, *seed),
        "none": ("--rust", "", *seed),
    }
    with ThreadPoolExecutor(2) as pool:
        came = dict(zip(runs, pool.map(lambda args: script(*args), runs.values())))

    code, out = came["equal"]
    check("in both places, every kind: no difference, exit code 0, with antennas listed over HTTP, "
          "over HTTPS, by datagrams and by both together", code == 0 and "DIFFERENCE" not in out
          and all(f"{kind}: 8 seeds, 0 differ\n" in out for kind in C.KINDS) and re.search(
              r"^antennas listed: [1-9]\d* over HTTP, [1-9]\d* over HTTPS, [1-9]\d* by datagrams, "
              r"[1-9]\d* by both together$", out, re.M), flat(out))

    for what, kind, field, theirs, ours in (
            ("header", "web", "what was sent", r"Accept: \*/\*", "Accept: text/html"),
            ("port", "cli", "what was sent", r"127\.0\.0\.9:80'", "127.0.0.9:81'"),
            ("title", "udp", "standard output", "Uptime|Encendido", " Up ")):
        code, out = came[what]
        told = re.findall(rf"^DIFFERENCE     {kind}, seed (\d+)$", out, re.M)
        first = out[out.find("DIFFERENCE"):]
        seed_args = C.case_of(kind, int(told[0])).args if told else None
        values = re.search(rf"^  {field}:\n    the \w+ one: (.*)\n    the \w+ one: (.*)$", out,
                           re.M)
        check(f"a copy that has another {what}, in the Rust one's place: exit code 1, with the "
              "seed, its command line, both values and how to run it again", code == 1 and told
              and f"airos-tui {seed_args}\n" in first
              and f"  again: python3 tests/compare_random.py --kind {kind} --seed {told[0]} "
              in first and values and re.search(theirs, values[1]) and ours in values[2]
              and ours not in values[1], flat(out))

    code, out = came["no time"]
    check("--timeout 0 in both places: nothing listed by datagrams, which it says, exit code 2",
          code == 2 and "udp: 2 seeds, 0 differ\n" in out
          and "cannot compare: the searches listed no antenna by datagrams" in out, flat(out))

    seen = []
    if os.path.exists(links):
        with open(links, encoding="utf-8") as f:
            seen = f.read().splitlines()
    check("inside a seed, where both programs run, only lo", len(seen) == 2 and all(
        link.split()[0] == "lo" and "127.0.0.1/8" in link for link in seen), str(seen))

    code, out = came["missing"]
    check("a command that is not there: exit code 2, with the seed and the reason", code == 2
          and "CANNOT COMPARE web, seed 5\n" in out and "FileNotFoundError" in out, flat(out))
    for what in ("three", "none"):
        code, out = came[what]
        check(f"--rust, {what}: exit code 2, and it says so", code == 2
              and "--rust needs a command, and goes twice at most" in out, flat(out))


if __name__ == "__main__":
    shutil.rmtree(BOX, ignore_errors=True)             # (of a run cut half way)
    os.makedirs(BOX)
    try:
        by_hand()
        wrong_lines()
        seeds()
        whole()
    finally:
        shutil.rmtree(BOX, ignore_errors=True)
    print("FAILURES:", fails if fails else "none")
    sys.exit(1 if fails else 0)
