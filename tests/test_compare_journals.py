"""Tests of the comparison of what both programs send (compare_journals.py; E02-REQ-50.2 to 53):
what it lets pass and what it does not, and what it says of it, on journals written by hand; the
script itself, with stand-ins for the simulator and for both programs, in a folder of its own
(AIROS_TEST_WORK/journals); and, with AIROS_SIM=rust, the whole of it on the real simulator, with
the Python program in the Rust one's place and with a copy of it that sends a header in another
place. Whatever opens a socket runs in a network namespace of its own (unshare -rn; INV-3)."""
import contextlib
import io
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

import _apart
import compare_journals as C
from _common import check, fails, HERE, PACKAGE, RUST_SIM, SIM_CMD, WORK

BOX = os.path.join(os.path.realpath(WORK), "journals")
NAME = "airos-tui-simulator"


def flat(text):
    """What a failed check shows, in one line."""
    return " | ".join(line.strip() for line in str(text).splitlines())[-1500:]


# -- journals written by hand --------------------------------------------------------------------

AGENT = "airos-tui/2.1.2"
HEADERS = [["Host", "127.0.0.20"], ["Accept-Encoding", "identity"], ["User-Agent", AGENT],
           ["Accept", "*/*"], ["Connection", "close"]]


def http(**fields):
    return {"v": 1, "seq": 1, "kind": "http", "t": 1_790_000_000.5, "at": "127.0.0.20:80",
            "peer": "127.0.0.1:40000", "method": "GET", "path": "/api/info/public", "query": [],
            "headers": HEADERS, "form": [], "files": [], "body_size": 0, "body_sha256": None,
            "answered": True, "status": 200, "cause": None, **fields}


def udp(**fields):
    return {"v": 1, "seq": 1, "kind": "udp", "t": 1_790_000_000.5, "at": "127.0.0.1:10001",
            "peer": "127.0.0.1:40001", "data": "01000000", "answered": True, **fields}


def session(cookie="0" * 32, token="1" * 32, language="en"):
    """A request of a session."""
    cookies = f"ui_language={language}; AIROS_68D79A98FBFF={cookie}"
    return http(headers=[*HEADERS, ["Cookie", cookies], ["X-CSRF-ID", token]])


FILE = {"name": "cfgfile", "filename": "a.cfg", "content_type": "application/octet-stream",
        "size": 3, "sha256": "a" * 64}


def upload(boundary="----airostui01", body="b" * 64, **fields):
    return http(**{"method": "POST", "path": "/cfgupl.cgi", "body_size": 321, "body_sha256": body,
                   "headers": [*HEADERS, ["Content-Length", "321"],
                               ["Content-Type", f"multipart/form-data; boundary={boundary}"]],
                   "form": [["x", "1"]], "files": [FILE], **fields})


def post(**fields):
    return http(**{"method": "POST", "path": "/apply.cgi", "form": [["a", "1"], ["_", "1"]],
                   "body_size": 7, "body_sha256": "c" * 64, **fields})


def result(journal, seeded=True, code=0, err=""):
    return {"code": code, "out": "", "err": err,
            "journals": {C.SIMULATORS: C.compared(journal, seeded)}}


CASE = C.Case("a case by hand", ["--discover"], 0, {})


def verdict(*cases):
    """The exit code and the output for these cases: (the case, what came of the Python program,
    what came of the Rust one)."""
    outcomes = {case.name: C.outcome(case, theirs, ours) for case, theirs, ours in cases}
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = _apart.verdict([case for case, _, _ in cases], lambda case: case.args,
                              lambda case: outcomes[case.name])
    return code, out.getvalue()


def told(theirs, ours, seeded=True):
    """The exit code and the output for two journals."""
    return verdict((CASE, result(theirs, seeded), result(ours, seeded)))


def may_differ():
    print("=== what C12 lists ===")
    query = [["cc", "840"], ["_", "1"], ["timestamp", "2"]]
    later = {"seq": 7, "t": 1_790_000_009.25, "peer": "127.0.0.1:50000"}
    renamed = [[name.upper(), value] for name, value in HEADERS]
    other = [[name, value.replace("2.1.2", "0.0.0")] for name, value in HEADERS]
    pairs = [
        ("seq, t and peer of a request", [http()], [http(**later)], True),
        ("seq, t and peer of a datagram", [udp()], [udp(**later)], True),
        ("the version in User-Agent", [http()], [http(headers=other)], True),
        ("the headers' names in another case", [http()], [http(headers=renamed)], True),
        ("the multipart boundary, in Content-Type and in the body's hash", [upload()],
         [upload("----airostui02", "d" * 64)], True),
        ("the value of _ and timestamp in a query", [http(query=query)],
         [http(query=[["cc", "840"], ["_", "3"], ["timestamp", "4"]])], True),
        ("how many equal datagrams there are in a row", [udp(), udp(at="127.0.0.2:10001")],
         [udp(), udp(**later), udp(), udp(at="127.0.0.2:10001"), udp(at="127.0.0.2:10001")], True),
        ("the mix of requests and datagrams", [http(), udp(), http(path="/")],
         [udp(), http(), http(path="/")], True),
        ("the session's cookie and X-CSRF-ID, with no --seed", [session()],
         [session("2" * 32, "3" * 32)], False)]
    for what, theirs, ours, seeded in pairs:
        both_ways = [told(theirs, ours, seeded), told(ours, theirs, seeded)]
        check(f"{what}: equal, exit code 0", theirs != ours
              and all(code == 0 and "equal " in out for code, out in both_ways), flat(both_ways))
    code, out = told([entry for _, theirs, _, _ in pairs for entry in theirs],
                     [entry for _, _, ours, _ in pairs for entry in ours], False)
    check("all of it at once: equal, exit code 0", code == 0, flat(out))


def may_not_differ():
    print("=== and nothing else ===")
    entries = {"a request": http(), "a POST": post(), "an upload": upload(), "a datagram": udp()}
    for what, entry in entries.items():
        free = set()
        for field in entry.keys() - {"kind"}:
            other = [*entry[field], ["x", "1"]] if field in ("query", "headers") else "other"
            code, _ = told([entry], [{**entry, field: other}])
            if code == 0:
                free.add(field)
        parts = {"body_sha256"} if what == "an upload" else set()
        check(f"{what}, each field changed: a difference, but in {', '.join(C.IGNORED)}"
              + (" and the body's hash" if parts else ""), free == {*C.IGNORED, *parts}, str(free))
    unanswered = {"answered": False, "status": None, "cause": "failed"}
    agent = [[name, value + " (x)" if name == "User-Agent" else value] for name, value in HEADERS]
    brand = [[name, value.replace("tui", "gui")] for name, value in HEADERS]
    second = udp(at="127.0.0.2:10001")
    pairs = [
        ("at", http(), http(at="127.0.0.20:8080")), ("the method", http(), http(method="HEAD")),
        ("the path", http(), http(path="/")), ("the status", http(), http(status=404)),
        ("the cause", http(**unanswered), http(**{**unanswered, "cause": "moved"})),
        ("a query's value", http(query=[["cc", "840"]]), http(query=[["cc", "484"]])),
        ("the name of what may have another value in a query", http(query=[["_", "1"]]),
         http(query=[["timestamp", "1"]])),
        ("a query with no _", http(query=[["_", "1"]]), http()),
        ("a form's value", post(), post(form=[["a", "2"], ["_", "1"]])),
        ("the value of _ in a form", post(), post(form=[["a", "1"], ["_", "2"]])),
        ("the order of a form", post(), post(form=[["_", "1"], ["a", "1"]])),
        ("the body's size", post(), post(body_size=8)),
        ("the body's hash", post(), post(body_sha256="d" * 64)),
        ("a file's hash", upload(), upload(files=[{**FILE, "sha256": "d" * 64}])),
        ("a file's name", upload(), upload(files=[{**FILE, "filename": "b.cfg"}])),
        ("a part of an upload", upload(), upload(form=[["x", "2"]])),
        ("an upload's size", upload(), upload(body_size=322)),
        ("the boundary in quotes", upload(), upload('"----airostui01"')),
        ("what follows the version in User-Agent", http(), http(headers=agent)),
        ("the program's name in User-Agent", http(), http(headers=brand)),
        ("a datagram", udp(), udp(data="02000000")),
        ("the session's cookie, with --seed", session(), session("2" * 32)),
        ("X-CSRF-ID, with --seed", session(), session(token="3" * 32))]
    there = ("only one has it there:\n", "the Python one has no such entry there\n",
             "the Rust one has no such entry there\n")
    pairs = [(what, [theirs], [ours], True) for what, theirs, ours in pairs] + [
        ("another cookie, with no --seed", [session()], [session(language="es")], False),
        ("a session's cookie and its token missing, with no --seed", [session()], [http()], False),
        ("the order of two requests, each of which only one has there", [http(), http(path="/")],
         [http(path="/"), http()], True, *there),
        ("the order of two datagrams, each of which only one has there", [udp(), second],
         [second, udp()], True, *there),
        ("a datagram sent again after another", [udp(), second], [udp(), second, udp()], True),
        ("how many equal requests there are in a row", [http()], [http(), http()], True)]
    for what, theirs, ours, seeded, *words in pairs:
        both_ways = [told(theirs, ours, seeded), told(ours, theirs, seeded)]
        check(f"{what}: different, exit code 1", all(
            code == 1 and all(word in out for word in ("DIFFERENCE ", *words))
            for code, out in both_ways), flat(both_ways))


def line(entry):
    """An entry as it is compared, which is what is shown of it."""
    [plain] = C.compared([entry])[entry["kind"]]
    return json.dumps(plain)


def said():
    print("=== what is said of a difference ===")
    host, encoding, agent, accept, close = HEADERS
    for what, headers in (
            ("changed", [host, encoding, agent, ["Accept", "text/html"], close]),
            ("moved", [host, encoding, accept, agent, close]),
            ("removed", [host, encoding, agent, close]),
            ("added", [host, encoding, agent, accept, ["Accept-Language", "en"], close])):
        theirs, ours = http(path="/"), http(path="/", headers=headers)
        for who, pair in (("the Rust one", (theirs, ours)), ("the Python one", (ours, theirs))):
            code, out = told(*([http(), entry, udp()] for entry in pair))
            check(f"a header {what}, in {who}: exit code 1, with the case, the number of the entry "
                  "and both lines", code == 1 and f"DIFFERENCE     {CASE.name}\n" in out
                  and "they differ in headers:\n" in out and all(
                      f"  {name}, http entry 2: {line(entry)}\n" in out for name, entry
                      in zip(("the Python one", "the Rust one"), pair)), flat(out))
    whole = [http(), http(path="/"), udp()]
    for what, entry, at in (("a request", http(path="/poll.cgi"), 1), ("the last one", http(), 2),
                            ("a datagram to another address", udp(at="127.0.0.2:10001"), 3)):
        more = [*whole[:at], entry, *whole[at:]]
        number = 1 + sum(one["kind"] == entry["kind"] for one in whole[:at])
        for has, lacks in (("Python", "Rust"), ("Rust", "Python")):
            code, out = told(more, whole) if has == "Python" else told(whole, more)
            check(f"one entry more, {what}, in the {has} one: exit code 1, with that entry alone, "
                  "and that the other has none there", code == 1
                  and f"the {has} one, {entry['kind']} entry {number}: {line(entry)}\n" in out
                  and f"the {lacks} one has no such entry there\n" in out
                  and out.count("only one has it there:") == 1 and "they differ" not in out,
                  flat(out))
    datagrams = udp(), udp(data="02000000")
    code, out = told(*([*(http(path=f"/{who}{n}") for n in range(9)), datagrams[who]]
                       for who in (0, 1)))
    check("many requests and a datagram: the first requests, how many more, and the datagram",
          code == 1 and out.count("they differ in path:") == C.SHOWN
          and f"(http: {9 - C.SHOWN} more)\n" in out and "they differ in data:\n" in out
          and all(f"one, udp entry 1: {line(entry)}\n" in out for entry in datagrams)
          and "(udp: " not in out, flat(out))


class Client:
    """A client made by hand, with no socket: what it sends, piece by piece, and then it closes."""

    def __init__(self, *pieces):
        self.pieces = list(pieces)

    def recv(self, _size):
        return self.pieces.pop(0) if self.pieces else b""


def other_web():
    print("=== the journal of the script's own web ===")
    path, reads, serve = os.path.join(BOX, "other"), [], _apart.serve
    _apart.serve = lambda ip, port, answer, read: reads.append(read)
    try:
        C.other_web(path, C.NO_ANTENNA)
    finally:
        _apart.serve = serve

    def leaves(*pieces):
        """The entries that a connection with that leaves."""
        before = len(open(path, encoding="utf-8").readlines())
        reads[0](Client(*pieces), ("127.0.0.1", 40000))
        return [json.loads(text) for text in open(path, encoding="utf-8").readlines()[before:]]

    def entry(n, **fields):
        return http(seq=n, at=f"{C.ANTENNA}:{C.OTHER}", **fields)
    head = "".join(["GET /api/info/public?_=1&x= HTTP/1.1\r\n",
                    *(f"{name}: {value}\r\n" for name, value in HEADERS)]).encode()
    query = [["_", "1"], ["x", ""]]
    for n, (what, pieces, headers) in enumerate((
            ("a whole head, in pieces", (head[:30], head[30:], b"\r\n"), HEADERS),
            ("a head cut after some headers", (head,), HEADERS),
            ("a head cut inside a header's name", (head + b"X-Cut",), HEADERS),
            ("a head cut after its request line", (head.partition(b"\r\n")[0],), [])), 1):
        came = leaves(*pieces)
        check(f"{what}: an entry with what came", [{**one, "t": 0} for one in came]
              == [{**entry(n, query=query, headers=headers), "t": 0}], flat(came))
    for what, pieces in (("a connection closed before its first byte", ()),
                         ("a blank request line", (b"\r\n",)),
                         ("one with headers under it", (b" \r\nHost: x\r\n\r\n",))):
        came = leaves(*pieces)
        check(f"{what}: no entry", came == [], flat(came))


def not_compared():
    print("=== what could not be compared, on journals by hand ===")
    good, moved = result([http()]), result([http(headers=HEADERS[::-1])])
    named = CASE._replace(must_have={C.SIMULATORS: [C.asks(80, C.ANTENNA)]})
    for what, case, theirs, ours, reasons in (
            ("the named entry, in neither", named, result([http(path="/")]),
             result([http(path="/")]), ["the Python one: the simulator's journal has no entry like",
                                        "the Rust one: the simulator's journal has no entry like"]),
            ("the named entry, with another Host", named, *[result([http(headers=[
                ["Host", f"{C.ANTENNA}:80"], *HEADERS[1:]])])] * 2, ["has no entry like"]),
            ("a case that names no entry, and nothing sent", CASE, result([]), result([]),
             ["the Python one: it sent nothing", "the Rust one: it sent nothing"]),
            ("another exit code of the Python one", named, result([http()], code=1, err="planted"),
             good, ["the Python one: it ended with 1, not 0\n  planted"]),
            ("a program that had to be killed", named, good, {**good, "code": None},
             ["the Rust one: it did not end in"]),
            ("both with another exit code", named, *[result([http()], code=2)] * 2,
             ["the Python one: it ended with 2, not 0", "the Rust one: it ended with 2, not 0"]),
            ("one that could not be run", named, good, {"failed": "planted"},
             ["the Rust one: planted"])):
        code, out = verdict((case, theirs, ours))
        check(f"{what}: exit code 2, with the case and the reason", code == 2
              and f"CANNOT COMPARE {case.name}\n" in out and all(why in out for why in reasons)
              and "they differ" not in out, flat(out))
    code, out = verdict((named, good, {**moved, "code": 1}))
    check("another exit code of the Rust one, and another journal: exit code 2, and both told",
          code == 2 and "the Rust one: it ended with 1, not 0" in out
          and "they differ in headers:" in out, flat(out))
    code, out = verdict((named, good, moved), (named._replace(name="another"), good,
                                               {"failed": "planted"}),
                        (named._replace(name="the last"), good, good))
    check("a case that differs, one that could not be compared and one that is equal: exit code 2, "
          "and all told", code == 2 and f"DIFFERENCE     {CASE.name}\n" in out
          and "they differ in headers:" in out and "CANNOT COMPARE another\n" in out
          and "the Rust one: planted" in out and "equal          the last\n" in out
          and re.search(r"^3 cases in \d+ s: 1 differ, 1 could not be compared$", out, re.M),
          flat(out))
    for what, text in (("with a broken line", '{"v": 1, "kind"'), ("with no kind", '{"v": 1}\n'),
                       ("with an entry of another kind", '{"kind": "tcp"}\n'), ("that is not there",
                                                                                None)):
        path = os.path.join(BOX, "journal")
        if text is None:
            os.unlink(path)
        else:
            write("journal", text)
        try:
            why = f"read: {C.read(C.SIMULATORS, path, True)}"
        except _apart.Failed as e:
            why = str(e)
        check(f"a journal {what}: it cannot be read", why.startswith(
            "the simulator's journal cannot be read: "), why)
    silent = [case.name for case in C.CASES if not any(case.must_have.values())]
    check("each case of the script names an entry", C.CASES and not silent, str(silent))


# -- the script, with stand-ins ------------------------------------------------------------------

# In the simulator's place: its journal has the lines that each connection sends it. HOW says what
# is wrong with it. Like the real one, it ends when its standard input does.
SIMULATOR = """import os, socket, sys, threading
how = os.environ["HOW"]
args = dict(zip(sys.argv[1:], sys.argv[2:]))
if how == "ends at once":
    sys.exit("planted: it cannot start")

def listen():
    web = socket.create_server((args["--mgmt-ip"], int(args["--port"])))
    while True:
        with web.accept()[0] as client:
            lines = client.makefile(encoding="utf-8").read()
            if how == "ends later":
                print("planted: it ends", file=sys.stderr, flush=True)
                os._exit(3)
            with open(args["--journal"], "a", encoding="utf-8") as journal:
                journal.write(lines[:-9] if how == "cuts its journal" else lines)

if how != "is deaf":
    threading.Thread(target=listen, daemon=True).start()
sys.stdin.read()
"""
# In the place of a program: it sends that simulator the lines that SAYS has for it.
PROGRAM = f"""import json, os, socket, sys
says = json.loads(os.environ["SAYS"])[WHO]
with socket.create_connection(({C.ANTENNA!r}, 80)) as web:
    web.sendall("".join(json.dumps(entry) + "\\n" for entry in says["journal"]).encode())
    web.shutdown(socket.SHUT_WR)
    web.recv(1)
if says["code"] is None:
    sys.stdin = open(os.pipe()[0])
    sys.stdin.read()
print("planted: it says so", file=sys.stderr)
sys.exit(says["code"])
"""
BUILT = "2026-01-02 03:04"
FIRST = C.CASES[0].name
GOOD = ([http()], 0)                   # what a program sends, and its exit code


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


def box():
    """The script, and what it runs; the paths of the simulator and of the Rust program, and the
    command in that one's place."""
    for name in ("_apart.py", "_binary.py", "compare_journals.py", "tls_front.py"):
        os.makedirs(os.path.join(BOX, "tests"), exist_ok=True)
        shutil.copy(os.path.join(HERE, name), os.path.join(BOX, "tests"))
    stand_in = write("simulator.py", SIMULATOR)
    debug = write(f"rust/target/debug/{NAME}", "#!/bin/sh\nexec "
                  f'{shlex.join([sys.executable, "-I", stand_in])} "$@"\n', 0o755, BUILT)
    source = write("rust/src/lib.rs", "", when="2026-01-01 03:04")
    write(f"rust/target/debug/{NAME}.d", f"{debug}: {source}\n")
    # (without an __init__.py, an airos_tui installed elsewhere would go before this one)
    write("airos_tui/__init__.py", "")
    write("airos_tui/__main__.py", PROGRAM.replace("WHO", "0"))
    command = shlex.join([sys.executable, write("program.py", PROGRAM.replace("WHO", "1"))])
    rust = write("rust/target/debug/airos-tui", f'#!/bin/sh\nexec {command} "$@"\n', 0o755, BUILT)
    write("rust/target/debug/airos-tui.d", f"{rust}: {source}\n")
    return debug, rust, command


def script(program, *args, theirs=GOOD, ours=GOOD, how="", **env):
    """The box's script on FIRST, with that in the Rust program's place (none: the box's own), what
    each program sends and its exit code: its exit code and its output."""
    says = json.dumps([{"journal": journal, "code": code} for journal, code in (theirs, ours)])
    env = {**{k: v for k, v in os.environ.items() if k not in ("AIROS_SIM_BIN", "AIROS_TUI_BIN")},
           "HOW": how, "SAYS": says, **env}
    place = [] if program is None else ["--rust", program]
    r = subprocess.run([sys.executable, os.path.join(BOX, "tests", "compare_journals.py"), *place,
                        *(args or [FIRST])], env=env, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, timeout=600)
    return r.returncode, r.stdout


def stand_ins():
    print("=== the script, with stand-ins for the simulator and the programs ===")
    debug, rust, program = box()
    code, out = script(program, theirs=([http(), udp(), udp()], 0), ours=([udp(), http(seq=9)], 0))
    check("equal journals: exit code 0, and first what it runs and when it was built", code == 0
          and out.splitlines()[:3] == [f"in the Rust program's place: {program}",
                                       f"its simulator: {debug} (built {BUILT})",
                                       f"equal          {FIRST}"], flat(out))
    moved = [http(headers=HEADERS[::-1])]
    code, out = script(program, ours=(moved, 0))
    check("a header in another place: exit code 1, with the case and both lines", code == 1
          and f"DIFFERENCE     {FIRST}\n" in out and line(http()) in out and line(moved[0]) in out,
          flat(out))
    code, out = script(None)
    check("with no --rust, the debug build of the Rust program: equal journals, exit code 0, and "
          "first the path of both and when each was built", code == 0
          and out.splitlines()[:3] == [f"the Rust program: {rust} (built {BUILT})",
                                       f"its simulator: {debug} (built {BUILT})",
                                       f"equal          {FIRST}"], flat(out))
    code, out = script(None, ours=(moved, 0))
    check("  and a header that it alone sends in another place: exit code 1, with its line as the "
          "Rust one's", code == 1 and f"the Python one, http entry 1: {line(http())}\n" in out
          and f"the Rust one, http entry 1: {line(moved[0])}\n" in out, flat(out))
    cases = [
        ("a simulator that ends as it starts", {"how": "ends at once"},
         "the simulator does not listen: planted: it cannot start"),
        ("one that ends by itself later", {"how": "ends later"},
         "the simulator ended by itself: planted: it ends"),
        ("a journal that is cut", {"how": "cuts its journal"},
         "the simulator's journal cannot be read: JSONDecodeError"),
        ("the named entry is not there", {"theirs": ([http(path="/")], 0),
                                          "ours": ([http(path="/")], 0)},
         "the simulator's journal has no entry like"),
        ("another exit code", {"ours": ([http()], 1)},
         "the Rust one: it ended with 1, not 0\n  planted: it says so"),
        ("a command that is not there", {"program": os.path.join(BOX, "nothing")},
         "FileNotFoundError"),
        ("unshare, not allowed", {"PATH": os.pathsep.join([os.path.join(BOX, "bin"),
                                                           os.environ["PATH"]])},
         "unshare: planted: Operation not permitted")]
    write("bin/unshare", "#!/bin/sh\necho 'unshare: planted: Operation not permitted' >&2\n"
          "exit 1\n", 0o755)
    with ThreadPoolExecutor(2) as pool:
        results = pool.map(lambda case: script(**{"program": program, **case[1]}), cases)
    for (what, _, why), (code, out) in zip(cases, results):
        check(f"{what}: exit code 2, with the case and the reason", code == 2
              and f"CANNOT COMPARE {FIRST}\n" in out and why in out, flat(out))
    empty = os.path.join(BOX, "empty")
    os.makedirs(empty)
    code, out = script(program, PATH=empty)
    check("no unshare: exit code 2, it says so, and nothing starts", code == 2
          and out == "cannot compare: there is no unshare\n", flat(out))
    for what, args, said in (
            ("a case that there is not", ["no such case"], "no case has that name"),
            ("no command in the Rust program's place", ["--rust", "", FIRST],
             "--rust needs a command")):
        code, out = script(program, *args)
        check(f"{what}: exit code 2, and it says so", code == 2 and said in out, flat(out))

    # (with less patience, for what never comes)
    apart = os.path.join(BOX, "tests", "_apart.py")
    text = open(apart, encoding="utf-8").read()
    hasty = re.sub(r"^PATIENCE = \d+", "PATIENCE = 8", text, flags=re.M)
    check("(the box's copy has less patience)", hasty != text)
    write("tests/_apart.py", hasty)
    with ThreadPoolExecutor(2) as pool:
        deaf, endless = pool.map(lambda kw: script(program, **kw), (
            {"how": "is deaf"}, {"ours": ([http()], None)}))
    for what, (code, out), why in (
            ("a simulator that never listens", deaf, "the simulator does not listen: "),
            ("a program that never ends", endless, "the Rust one: it did not end in 8 s")):
        check(f"{what}: exit code 2, with the case and the reason", code == 2
              and f"CANNOT COMPARE {FIRST}\n" in out and why in out, flat(out))


# -- the script, on the Rust simulator -------------------------------------------------------------

def whole():
    print("=== the script, on the Rust simulator ===")

    def real(*command):
        """It, with that in the Rust program's place: its exit code, its output, and what it says of
        each case."""
        r = subprocess.run([sys.executable, os.path.join(HERE, "compare_journals.py"), "--rust",
                            shlex.join([sys.executable, *command])], text=True, timeout=600,
                           env={**os.environ, "AIROS_SIM_BIN": SIM_CMD[0]}, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT)
        return r.returncode, r.stdout, {
            case.name: said for case in C.CASES for said in ("equal", "DIFFERENCE")
            if f"\n{said:<15}{case.name}\n" in r.stdout}

    code, out, said = real("-m", "airos_tui")
    check("the Python program twice: equal in every case, exit code 0", code == 0
          and said == dict.fromkeys([case.name for case in C.CASES], "equal"), flat(out))
    copy = os.path.join(BOX, "moved", "airos_tui")
    shutil.copytree(PACKAGE, copy, ignore=shutil.ignore_patterns("__pycache__"))
    path = os.path.join(copy, "device", "discovery.py")
    text = open(path, encoding="utf-8").read()
    agent, accept = '"User-Agent": USER_AGENT', '"Accept": "*/*"'
    check("(the copy sends Accept before User-Agent)", text.count(f"{agent}, {accept}") == 1)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text.replace(f"{agent}, {accept}", f"{accept}, {agent}"))
    code, out, said = real(copy)
    asks = {case.name: any(like["kind"] == "http" for entries in case.must_have.values()
                           for like in entries) for case in C.CASES}
    check("a copy of it that sends a header in another place: different in each case with a "
          "request, and in no other, exit code 1", code == 1 and set(asks.values()) == {True, False}
          and said == {name: "DIFFERENCE" if any_request else "equal"
                       for name, any_request in asks.items()}
          and set(re.findall(r"they differ in (.*):$", out, re.M)) == {"headers"}, flat(out))


if __name__ == "__main__":
    shutil.rmtree(BOX, ignore_errors=True)             # (of a run cut half way)
    os.makedirs(BOX)
    try:
        may_differ()
        may_not_differ()
        said()
        other_web()
        not_compared()
        stand_ins()
        if RUST_SIM:
            whole()
        else:
            print("(the script on the Rust simulator: with AIROS_SIM=rust)")
    finally:
        shutil.rmtree(BOX, ignore_errors=True)
    print("FAILURES:", fails if fails else "none")
    sys.exit(1 if fails else 0)
