"""Tests of the random comparison of both simulators (compare_sims.py; E01-REQ-71 to 74): what it
lets pass and what it does not, on answers written by hand; what a run as long as CI's must reach,
on results made by hand; and, with a Python simulator in the place of the Rust one (STAND_IN), the
binary that it names and the panics that it sees. It needs no Rust binary, so it is the same with
AIROS_SIM=rust. Its simulators run in network namespaces of their own (unshare -rn)."""
import argparse
import ast
import collections
import contextlib
import gzip
import hashlib
import io
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
import time
import types

import compare_sims as C
from _common import check, fails, HERE, ROOT, WORK

BOX = os.path.join(os.path.realpath(WORK), "compare")
NAME = "airos-tui-simulator"


def flat(text):
    """What a failed check shows, in one line."""
    return " | ".join(line.strip() for line in str(text).splitlines())[-1500:]


# -- answers written by hand ----------------------------------------------------------------

DATE, SERVER = "Wed, 16 Dec 2026 10:00:00 GMT", "lighttpd"


def answer(body, date=DATE, server=SERVER, length=None):
    body = body.encode() if isinstance(body, str) else body
    return (f"HTTP/1.0 200 OK\r\nServer: {server}\r\nDate: {date}\r\nContent-Type: text/plain\r\n"
            f"Content-Length: {len(body) if length is None else length}\r\nX-Cfg-Modified: 0\r\n"
            "\r\n").encode() + body


def differ(theirs, ours, is_head=False):
    """What the comparison says of two answers: None, that they are equal."""
    return C.difference(C.read(theirs, "", is_head), C.read(ours, "", is_head))


def archive(files, level=9, when=1_700_000_000, **member):
    """A support file, with these texts and what `member` says of each of its files."""
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w") as tar:
        folder = tarfile.TarInfo("support")
        folder.type, folder.mode, folder.mtime = tarfile.DIRTYPE, 0o755, when
        tar.addfile(folder)
        for name, text in files.items():
            info = tarfile.TarInfo(f"support/{name}")
            info.size, info.mtime = len(text), when
            for field, value in member.items():
                setattr(info, field, value)
            tar.addfile(info, io.BytesIO(text.encode()) if info.isreg() else None)
    return gzip.compress(out.getvalue(), level, mtime=when)


def backup(seconds, md5=None, board="board.name=x"):
    """airOS 8's /cfg.cgi: its first part has the time, and then its md5."""
    head = f"# {seconds}\n#WA.v8.7.25\n{board}\n"
    lines = [*head.splitlines(), md5 or hashlib.md5(head.encode()).hexdigest()]
    return ("### PART ###\n" + "".join(f"#{line}\n" for line in lines)
            + "### PART ###\nradio.status=enabled\n")


def date(seconds):
    return time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime(1_790_000_000 + seconds))


def countdown(seconds):
    """airOS 6's, as its PPPoE page has it."""
    days, rest = divmod(seconds, 86400)
    clock = time.strftime("%H:%M:%S", time.gmtime(rest))
    return f"<td>{f'{days} day' + 's' * (days > 1) + ' ' if days else ''}{clock}</td>"


def both(**fields):
    """A JSON body as the web's answers write it, and as the support file does."""
    return json.dumps({"x": fields}), json.dumps({"x": fields}, indent=1)


DNS2 = "100.64.0.54"
# Each value that the clock writes: the bodies that have it, given its seconds; where to start; and
# constants under the same key, or in the same place, each with another one.
CLOCKS = {
    "uptime": (lambda s: both(uptime=s), (259200, 259200 + 3299, 7200, 7200 + 3299), [
        (both(uptime=a), both(uptime=b)) for a, b in (
            (5400, 5401), (864000, 864001), (259198, 259199), (262800, 262801), (7198, 7199),
            (10800, 10801))]),
    "rx_bytes": (lambda s: both(rx_bytes=s * 250_000, tx_bytes=7), (0, 4000), [
        (both(tx_bytes=7, rx_bytes=10677), both(tx_bytes=7, rx_bytes=10678))]),
    "tx_bytes": (lambda s: (*both(rx_bytes=7, tx_bytes=s * 500_000),
                            *both(rx_bytes=7, tx_bytes=s * 500_000, rx_pps=1)), (0, 4000), [
        (both(tx_bytes=15628, rx_bytes=7), both(tx_bytes=15629, rx_bytes=7))]),
    "time": (lambda s: both(time=date(s)), (0, 86000), [
        (both(time="10:00:00"), both(time="10:00:01")),
        (both(since=date(0)), both(since=date(1)))]),
    "last_sync": (lambda s: both(last_sync=date(s)), (0, 86000), [
        (both(last_sync="10:00:00"), both(last_sync="10:00:01"))]),
    # (it counts milliseconds and starts again at 2 ** 32; UISP's, under the same key, is a date)
    "timestamp": (lambda s: both(timestamp=s * 1000 % 2 ** 32), (0, 1000, 2 ** 32 // 1000 - 100), [
        (both(timestamp=date(0)), both(timestamp=date(1)))]),
    # (0: no test mode)
    "time_left": (lambda s: both(time_left=s), (1, 1000), [
        (both(time_left=0), both(time_left=1)), (both(time_left=-5), both(time_left=-6))]),
    # (a traceroute's is whether a hop answered)
    "timeout": (lambda s: both(timeout=s), (0, 600), [
        (both(timeout=True), both(timeout=False))]),
    # (only /api/pppoe/info has it: the support file does not)
    "PPPoE's duration": (lambda s: both(dns2=DNS2, duration=s)[:1], (0, 600), [
        (both(duration=5), both(duration=6)),
        (both(dns2="1.1.1.1", duration=5), both(dns2="1.1.1.1", duration=6))]),
    "PPPoE's countdown": (lambda s: [countdown(s)], (0, 86400 - 100, 2 * 86400 - 100), [
        (["<td>100.64.0.1</td>"], ["<td>100.64.0.2</td>"]),
        (['<td class="f">00:05:00</td>'], ['<td class="f">00:05:01</td>']),
        (["<td>00:05:00 (x)</td>"], ["<td>00:05:01 (x)</td>"])]),
    "the uptime file": (lambda s: [archive({"uptime": f"{s}\n"})], (0, 4000), [
        ([archive({"other": "100\n"})], [archive({"other": "101\n"})])]),
    # (with an md5 that is not its own, it is no backup of the simulator's)
    "the backup's time": (lambda s: [backup(1_790_000_000 + s)], (0, 4000), [
        ([backup(1_790_000_000, md5="0" * 32)], [backup(1_790_000_001, md5="0" * 32)]),
        ([backup(1_790_000_000, board="a=1")], [backup(1_790_000_000, board="a=2")])]),
}


def clock():
    print("=== the values that the clock writes ===")
    check("each one has its case here", list(CLOCKS) == [
        *(name for name, _, _ in C.CLOCK), "the backup's time"], str(list(CLOCKS)))
    for name, (bodies, starts, constants) in CLOCKS.items():
        def apart(seconds, bodies=bodies, starts=starts):
            """What is said of each pair of answers with those seconds between them, both ways."""
            for start in starts:
                for a, b in zip(bodies(start), bodies(start + seconds)):
                    yield differ(answer(a), answer(b))
                    yield differ(answer(b), answer(a))
        near, far = list(apart(300)), list(apart(301))
        check(f"{name}: 300 s apart, equal; 301 s, different", not any(near) and all(far),
              flat((near, far)))
        same = [a for left, right in constants for a, b in zip(left, right)
                if not differ(answer(a), answer(b))]
        check(f"{name}: a constant in its place is compared exactly", not same, flat(same))


def lengths():
    print("=== Content-Length ===")
    good, bad = answer("abc"), answer("abc", length=4)
    check("one answer's is not its body's: different, whichever it is",
          differ(good, bad) and differ(bad, good))
    check("neither is its body's: different, though they are the same bytes", differ(bad, bad))
    check("each is its own body's: equal", not differ(good, good))
    check("a HEAD's, which has no body, is compared as it is written",
          not differ(answer("", length=3), answer("", length=3), True)
          and differ(answer("", length=3), answer("", length=4), True))


def every_byte():
    print("=== everything else, byte by byte ===")
    for where, body in (("a head or a body", '{"a": 1, "b": "x"}\r\n\r\n'),
                        ("a backup", backup(1_790_000_000))):
        raw = answer(body)
        free = {raw.index(value.encode()) + n for value in (DATE, SERVER)
                for n in range(len(value))}
        passed = {at for at in range(len(raw))
                  if not differ(raw, raw[:at] + bytes([raw[at] ^ 1]) + raw[at + 1:])}
        check(f"a byte changed in {where} is a difference, but in the values of Date and Server",
              passed == free, str(sorted(passed ^ free)))
    raw = answer("x")
    check("a line of the head that is missing, or in another place, is a difference",
          differ(raw, raw.replace(f"Date: {DATE}\r\n".encode(), b""))
          and differ(raw, raw.replace(b"X-Cfg-Modified: 0\r\n", b"").replace(
              b"Content-Type", b"X-Cfg-Modified: 0\r\nContent-Type")))
    check("another Date and another Server are none",
          not differ(raw, raw.replace(DATE.encode(), b"Thu, 17 Dec 2026 11:11:11 GMT")
                     .replace(SERVER.encode(), b"lighttpd Python/3.15.3")))

    print("=== the support file ===")
    files = {"system.cfg": "a=1\nb=2\n", "log": "x\n"}
    same = answer(archive(files))
    check("compressed otherwise, or with files of another time: equal", all(
        other != same and not differ(same, other) for other in (
            answer(archive(files, level=1)), answer(archive(files, when=1_700_009_999)))))
    for what, other in (
            ("a byte of a file", archive({**files, "log": "y\n"})),
            ("a file's name", archive({"system.cfg": files["system.cfg"], "Log": "x\n"})),
            ("a file less", archive({"system.cfg": files["system.cfg"]})),
            ("the files' order", archive(dict(reversed(files.items())))),
            ("a file's mode", archive(files, mode=0o600)),
            ("its owner's number", archive(files, uid=1)),
            ("its group's number", archive(files, gid=1)),
            ("its owner's name", archive(files, uname="root")),
            ("its group's name", archive(files, gname="root")),
            ("an archive cut short", archive(files)[:-9])):
        check(f"{what}: different", differ(same, answer(other)))
    check("a file's type: different", differ(answer(archive({"empty": ""})), answer(
        archive({"empty": ""}, type=tarfile.FIFOTYPE))))


# -- what it must reach ---------------------------------------------------------------------

def served(version):
    """The pages of a version: each text in the code of its web that is whole a path, however the
    code compares it."""
    with open(os.path.join(ROOT, "airos_simulator", f"web{version}.py"), encoding="utf-8") as f:
        tree = ast.parse(f.read())
    texts = {node.value for node in ast.walk(tree)
             if isinstance(node, ast.Constant) and isinstance(node.value, str)}
    return {text for text in texts if re.fullmatch(r"/(?!/)[\w./-]*", text)}


class Canned:
    """In the place of a Simulator: one that always gives the same answer."""

    def __init__(self, raw):
        self.raw, self.sent = raw, []

    def put(self, at, raw):
        self.sent.append(raw)

    def take(self):
        return C.Told(self.raw, "", "")

    finish = take


def asks(status):
    """The Result of a whole device, an airOS 8, whose answers all have that status and, for its
    client to go on, a session and a configuration; and its requests."""
    raw = answer("a=1\n").replace(b"200 OK", status.encode()).replace(
        b"X-Cfg", f"Set-Cookie: AIROS_{C.MAC}={'0' * 32}\r\nX-CSRF-ID: x\r\nX-Cfg".encode())
    client = next(client for client in map(C.Client, range(100))
                  if client.version == 8 and not client.slow)
    result, sims = C.Result(0, client), [Canned(raw), Canned(raw)]
    C.compare(client, sims, C.STEPS, result)
    return result, sims[0].sent


def verdict(devices=C.SEEDS, steps=C.STEPS, without=(None, None), given=(8, 6), **result):
    """The exit code and the output for a device of each version that reached every page but that
    one (version, page), and gave back a configuration if its version is in `given`."""
    results = []
    for version, pages in C.PAGES.items():
        client = types.SimpleNamespace(version=version, flags=["--airos", str(version)],
                                       given_back=int(version in given))
        results.append(C.Result(version, client))
        results[-1].pages.update(page for page in pages if (version, page) != without)
    for field, value in result.items():
        setattr(results[0], field, value)
    out = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
        code = C.verdict(results, argparse.Namespace(devices=devices, steps=steps, rust_flags=""))
    return code, out.getvalue()


def reached():
    print("=== what a run as long as CI's must reach ===")
    for version, wanted in C.PAGES.items():
        pages = served(version)
        check(f"airOS {version}: it requires the pages that the Python simulator serves",
              set(wanted) == pages and len(wanted) == len(pages),
              str(sorted(pages.symmetric_difference(wanted))))
    result, sent = asks("200 OK")
    check("each 200 counts for the path that its request asked for, also a malformed one's",
          len(sent) == C.STEPS and result.counts[C.MALFORMED, "200"] > 0
          and C.MALFORMED not in result.pages
          and result.pages == collections.Counter(map(C.asked, sent)), flat(result.pages))
    for status in ("403 Forbidden", "302 Found"):
        result, sent = asks(status)
        check(f"a {status[:3]} counts for none", len(sent) == C.STEPS and not result.pages,
              flat(result.pages))
    code, out = verdict()
    check("every page reached: exit code 0", code == 0 and "no difference" in out, flat(out))
    wrong = []
    for version, pages in C.PAGES.items():
        for page in pages:
            code, out = verdict(without=(version, page))
            if code != 2 or re.findall(r"^  (.*)$", out, re.M) != [
                    f"airOS {version}: no 200 for {page}"]:
                wrong.append((version, page, code, out))
    check("a page with no 200, whichever it is: exit code 2, and that page and its version named",
          not wrong, flat(wrong))
    for version, other in ((8, 6), (6, 8)):
        code, out = verdict(given=(other,))
        check(f"airOS {version}: no device gave back a configuration: exit code 2, and it says so",
              code == 2 and re.findall(r"^  (.*)$", out, re.M) == [
                  f"airOS {version}: no device gave back a configuration that it was sent"],
              flat(out))
    for which, run in (("devices", {"devices": C.SEEDS - 1}),
                       ("requests", {"steps": C.STEPS - 1})):
        code, out = verdict(**run, without=(8, "/"), given=())
        check(f"fewer {which} than CI's: it says that no page was required, and exit code 0",
              code == 0 and "no page was required" in out, flat(out))
    codes = [verdict(without=(8, "/"), **result)[0] for result in (
        {"difference": "x"}, {"failed": "x"}, {"difference": "x", "failed": "x"})]
    check("a difference goes before a page that is missing, and a device that could not be "
          "compared before both", codes == [1, 2, 2], str(codes))

    print("=== a configuration given back ===")
    client = next(client for client in map(C.Client, range(100)) if client.version == 8)

    def gives(cfg):
        client.learn("/getcfg.cgi", answer(C.config_text(cfg)))
        return client.given_back

    def sends(another):
        """A configuration of its own making that is another than the device's, or that is not."""
        while True:
            lines = client.changed().split("\n")
            cfg = dict(line.split("=", 1) for line in lines if "=" in line)
            if (C.without_passwords(cfg) != C.without_passwords(client.cfg)) == another:
                return cfg

    was = {"radio.status": "enabled", "a": "1", "users.1.password": "-"}
    check("the one that the device had, before any is sent: no", gives(was) == 0)
    sends(False)
    check("one sent that changes nothing: no", gives(was) == 0)
    sent = sends(True)
    check("the one of before, after another was sent: no", gives(was) == 0)
    check("the one sent, its passwords masked: yes, once",
          gives({**sent, "users.1.password": "-"}) == 1 and gives(sent) == 1)
    paths = [C.asked(raw) for raw in (b"GET /a.cgi?b=/c HTTP/1.1\r\nX: /d\r\n\r\n", b"GARBAGE\r\n")]
    check("a page is the path of the request's first line", paths == ["/a.cgi", ""], str(paths))


# -- the binary and its panics --------------------------------------------------------------

# The Python simulator with a panic of Rust's, as HOW says, on its standard error. Each start is a
# line in BOX/started.
STAND_IN = f"""import os, sys, threading, time
sys.path.insert(0, {ROOT!r})
from airos_simulator import main, server
how, box, handled = os.environ.get("HOW"), {BOX!r}, []
if "--journal" in sys.argv:                     # (which the Python simulator does not know)
    at = sys.argv.index("--journal")
    del sys.argv[at:at + 2]

def panic(when):
    text = "\\nthread '<unnamed>' (7) panicked at src/web8.rs:1:1:\\nplanted " + when
    print(text, file=sys.stderr, flush=True)

def late():
    while not os.path.exists(os.path.join(box, "finishing")):
        time.sleep(0.01)
    panic("late")
    open(os.path.join(box, "panicked"), "w").close()

def handle(self, handle=server.Handler.handle):
    try:
        handle(self)
    except Exception:
        if how != "raises":
            raise
        panic("at " + self.requestline)
    if self.raw_requestline:                    # (not the connection that sees if it listens)
        handled.append(self.requestline)
    if len(handled) == 2 and how == "answers":
        panic("at " + self.requestline)

def handle_one_request(self, handle=server.Handler.handle_one_request):
    if len(handled) == 1 and how in ("ends", "aborts"):
        if how == "ends":
            panic("at " + self.rfile.readline().decode("latin-1").rstrip())
        else:
            print("thread '<unnamed>' has overflowed its stack", file=sys.stderr, flush=True)
        os._exit(101)
    handle(self)

server.Handler.handle, server.Handler.handle_one_request = handle, handle_one_request
with open(os.path.join(box, "started"), "a") as f:
    f.write("started\\n")
if how in ("starts", "starts and goes on"):
    panic("at its start")
if how == "starts":
    os._exit(101)
if how == "late":
    threading.Thread(target=late, daemon=True).start()
main()
"""
# compare_sims.py, whose stand-in panics between the last look after a request and its end
LATE = f"""import os, sys, time
sys.path.insert(0, {os.path.join(BOX, "tests")!r})
import compare_sims as C
def finish(sim, finish=C.Simulator.finish):
    if sim.name == "Rust":
        open(os.path.join({BOX!r}, "finishing"), "w").close()
        while not os.path.exists(os.path.join({BOX!r}, "panicked")):
            time.sleep(0.01)
    return finish(sim)
C.Simulator.finish = finish
sys.exit(C.main())
"""
OLD, BUILT, NEW = (f"2026-01-0{day} 03:04" for day in (1, 2, 3))


def write(path, text, when, mode=0o644):
    """A file of the box, of that time; returns its path."""
    path = os.path.join(BOX, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    os.chmod(path, mode)
    seconds = time.mktime(time.strptime(when, "%Y-%m-%d %H:%M"))
    os.utime(path, (seconds, seconds))
    return path


def compare(*args, script="compare_sims.py", how="", **env):
    """The box's comparison of one device: its exit code, its output and whether a simulator
    started."""
    started = os.path.join(BOX, "started")
    with contextlib.suppress(FileNotFoundError):
        os.unlink(started)
    env = {**{k: v for k, v in os.environ.items() if k != "AIROS_SIM_BIN"}, "HOW": how, **env}
    script = os.path.join(BOX, "tests", script)
    r = subprocess.run([sys.executable, script, "--devices", "1", *args], env=env, text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=600)
    return r.returncode, r.stdout, os.path.exists(started)


def binary():
    print("=== the binary that it compares ===")
    stand_in = write("stand_in.py", STAND_IN, OLD)
    debug = write(f"rust/target/debug/{NAME}", "#!/bin/sh\nexec "
                  f'{shlex.join([sys.executable, "-I", stand_in])} "$@"\n', BUILT, 0o755)
    source = write("rust/src/lib.rs", "", OLD)
    write(f"rust/target/debug/{NAME}.d", f"{debug}: {source}\n", BUILT)
    first = f"the Rust simulator: {debug} (built {BUILT})"

    code, out, started = compare("--steps", "5")
    check("the debug build, newer than its sources: its path and when it was built in the first "
          "line, and it compares", code == 0 and started and out.splitlines()[0] == first
          and "5 requests to 1 devices" in out and "no page was required" in out, flat(out))
    write("rust/src/lib.rs", "", NEW)
    code, out, started = compare("--steps", "5")
    check("older than a source: exit code 2, that source named, and no simulator starts", code == 2
          and not started and out.splitlines()[0] == first and f"older than {source}:" in out,
          flat(out))
    code, out, started = compare("--steps", "5", AIROS_SIM_BIN=debug)
    check("the same one, named by AIROS_SIM_BIN: it compares", code == 0 and started
          and out.splitlines()[0] == first, flat(out))
    write("rust/src/lib.rs", "", OLD)


def panics():
    print("=== a panic of the Rust simulator ===")

    def seen(what, where, planted, *args, **kw):
        code, out, _ = compare(*args, **kw)
        flags = shlex.join(C.Client(0).flags)
        asked = re.search(r"^request:\n    (.*)$", out, re.M)
        planted = planted.format(asked=asked and asked[1])
        check(f"{what}: exit code 1, with its message, the seed, the flags and {where}", code == 1
              and f"panicked at src/web8.rs:1:1:\nplanted {planted}\n" in out
              and re.search(rf"^DIFFERENCE: seed 0, {where}", out, re.M)
              and f"flags: {flags}\n" in out
              and bool(asked) == where.startswith("request"), flat(out))
        return out

    out = seen("where the Python raises too, and neither answers", "request", "at {asked}",
               how="raises")
    check("  and neither did", out.count("    (no answer)\n") == 2, flat(out))
    out = seen("after its answer", "request 2", "at {asked}", "--steps", "5", how="answers")
    check("  and both had answered", "(no answer)" not in out, flat(out))
    seen("that ends the process", "request 2", "at {asked}", "--steps", "5", how="ends")
    seen("as it starts, though it goes on", "before the first request", "at its start",
         how="starts and goes on")
    journals = os.path.join(BOX, "journals")
    seen("as it starts, with no journal left", "before the first request", "at its start",
         "--journals", journals, how="starts")
    code, out, _ = compare("--steps", "5", "--journals", journals, how="answers")
    check("in a later request, with no journal left: exit code 2, and that journal named", code == 2
          and re.search(r"^DIFFERENCE: seed 0, request 2", out, re.M)
          and f"its journal {os.path.join(journals, '0.jsonl')} cannot be read" in out, flat(out))
    write("tests/late.py", LATE, OLD)
    seen("that comes late, after the last request", "request 1", "late", "--steps", "1",
         script="late.py", how="late")
    code, out, _ = compare("--steps", "5", how="aborts")
    check("one that ends by itself with no panic: exit code 2, with what it said", code == 2
          and "ended with 101: thread '<unnamed>' has overflowed its stack" in out, flat(out))


if __name__ == "__main__":
    shutil.rmtree(BOX, ignore_errors=True)             # (of a run cut half way)
    try:
        for name in ("_binary.py", "compare_sims.py"):
            os.makedirs(os.path.join(BOX, "tests"), exist_ok=True)
            shutil.copy(os.path.join(HERE, name), os.path.join(BOX, "tests"))
        os.symlink(os.path.join(ROOT, "airos_simulator"), os.path.join(BOX, "airos_simulator"))
        clock()
        lengths()
        every_byte()
        reached()
        binary()
        panics()
    finally:
        shutil.rmtree(BOX, ignore_errors=True)
    print("FAILURES:", fails if fails else "none")
    sys.exit(1 if fails else 0)
