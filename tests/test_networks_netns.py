"""Discovery and the active search on the networks of this computer, in an isolated network
namespace (unshare -rn, no sudo): with several addresses, with none, and beside webs that never
end their answer. Two veth pairs (v0-v1, w0-w1) have their other ends in a namespace of their
own, in a thread of this suite: there it hears what the program asks, and there is an antenna.
Nothing goes out to your networks: in these namespaces there are only lo and the veth pairs.

With AIROS_TUI_BIN it checks the Rust program that it names, in the place of the Python one
(E02-REQ-87.1), but for what only the Python one has (its screen) and what is looked at from inside
it: the list of this computer's addresses, a system that does not let it read them, and its
threads."""
import collections
import concurrent.futures
import contextlib
import ctypes
import fcntl
import io
import json
import os
import queue
import re
import shutil
import socket
import ssl
import subprocess
import sys
import threading
import time

if os.environ.get("AIROS_NETNS") != "1":          # start again inside the isolated namespace
    os.environ["AIROS_NETNS"] = "1"
    os.execvp("unshare", ["unshare", "-rn", sys.executable, os.path.abspath(__file__)])

from _common import check, fails, FakeUI, program, ROOT, suite, TUI  # noqa: E402
TUI_CMD = program()
RUST_TUI = TUI_CMD != [sys.executable, TUI]
T, S, XDG = suite("networks")
tr = T.tr

WEB = 8080                                         # the port of the antenna's web, at v1
ANTENNA = "192.168.1.5"
# What it says without an IPv4 address, as it was approved, in both languages.
NO_IPV4 = {
    "en": "This computer has no IPv4 address, so it cannot search a network: connect it to one "
          "and give it an address (by DHCP or by hand).",
    "es": "Este PC no tiene ninguna dirección IPv4, así que no puede buscar en ninguna red: "
          "conéctalo a una y dale una dirección (por DHCP o a mano)."}
# Other texts of --discover (msgids)
LOOKING = "Looking for Ubiquiti antennas on {where} ({seconds} s)…"
ASKING = ("Active search: asking {count} addresses for their web (ports {ports}); Ctrl+C to stop "
          "earlier…")
LISTENING = ("Listening for CDP and LLDP announcements on {ifaces} for {seconds} s (they are "
             "sent about once a minute; Ctrl+C to stop earlier)…")
NOBODY = "No airOS antenna answered on {where}."
NOT_HEARD = "No CDP or LLDP announcement was heard either."


def ip(*commands):
    """These ip commands, in order."""
    subprocess.run(["ip", "-batch", "-"], input="\n".join(commands) + "\n", text=True, check=True)


def apart():
    """This thread, and what it starts from now on, to a network namespace of its own."""
    if ctypes.CDLL(None, use_errno=True).unshare(0x40000000):              # CLONE_NEWNET
        raise OSError(ctypes.get_errno(), "unshare")


far = concurrent.futures.ThreadPoolExecutor(1, initializer=apart)


def there(work, *args, **kw):
    """work, in the namespace of the other end of the links."""
    return far.submit(work, *args, **kw).result()


def give(**addresses):
    """The addresses of this computer, and no other: give(v0=["10.0.0.5/30"])."""
    ip(*(f"{what} flush dev {name}" for name in ("v0", "w0") for what in ("addr", "neigh")),
       *(f"addr add {address} dev {name}" for name, those in addresses.items()
         for address in those))


# -- the other end: what arrives there, and an antenna -------------------------------------

arrived, marks = [], queue.Queue()         # (the interface, "query" or "web", from, to)
MARK = b"\xff" * 6 + bytes(6) + b"\x88\xb5"          # (a frame of this suite, to mark a moment)


def hear(iface):
    """Keep what arrives at iface: the queries of Ubiquiti discovery, and whom the active search
    asks for its web (ARP for its address or, if its MAC is already known, the connection)."""
    s = socket.socket(socket.AF_PACKET, socket.SOCK_RAW, socket.htons(3))
    s.bind((iface, 0))

    def loop():
        while True:
            frame, addr = s.recvfrom(65535)
            kind = frame[12:14]
            if addr[2] == 4:                                 # (PACKET_OUTGOING: not to it)
                continue
            if kind == MARK[12:14]:
                marks.put(iface)
            elif kind == b"\x08\x06" and frame[20:22] == b"\0\1":
                arrived.append((iface, "web", socket.inet_ntoa(frame[28:32]),
                                socket.inet_ntoa(frame[38:42])))
            elif kind == b"\x08\x00" and frame[23] == 6 and frame[47] & 0x12 == 2:    # (its SYN)
                arrived.append((iface, "web", socket.inet_ntoa(frame[26:30]),
                                socket.inet_ntoa(frame[30:34])))
            elif (kind == b"\x08\x00" and frame[23] == 17 and frame[36:38] == b"\x27\x11"
                  and frame[42:46] == T.DISCOVERY_QUERY):
                arrived.append((iface, "query", socket.inet_ntoa(frame[26:30]),
                                socket.inet_ntoa(frame[30:34])))
    threading.Thread(target=loop, daemon=True).start()


def asked():
    """What arrived at the other end since the last time: ({(interface, from, to): how many
    queries}, the addresses asked for their web)."""
    for end in near:
        end.send(MARK + bytes(46))
    for _ in near:
        marks.get(timeout=10)
    got = arrived[:]
    del arrived[:]
    return (collections.Counter((iface, src, dst) for iface, kind, src, dst in got
                                if kind == "query"),
            {dst for _, kind, _, dst in got if kind == "web"})


def antenna():
    """An airOS 8 at the other end: its web, and its answer to the general broadcast. It is this
    suite's own, as the Rust simulator takes addresses of 127.0.0.0/8 only."""
    dev = S.Device(8, "ubnt", "ubnt", 1, 10, mgmt_ip=ANTENNA)
    serve(("", WEB), whole)
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind(("", 10001))

    def loop():
        while True:
            data, addr = s.recvfrom(2048)
            if data == T.DISCOVERY_QUERY:
                with contextlib.suppress(OSError):           # (no route to another network)
                    s.sendto(dev.discovery_reply(), addr)
    threading.Thread(target=loop, daemon=True).start()


announcing = threading.Event()


def announce():
    """An antenna with factory settings that announces itself with CDP (while announcing)."""
    frame = S.cdp_frame(bytes.fromhex("68D79A98FBFF"), "AP-North-Tower", ["192.168.1.20"],
                        "eth0", S.FIRMWARE[8], S.MODEL[8])
    s = socket.socket(socket.AF_PACKET, socket.SOCK_RAW)
    s.bind(("v1", 0))

    def loop():
        while announcing.wait():
            s.send(frame)
            time.sleep(0.2)
    threading.Thread(target=loop, daemon=True).start()


# -- webs ----------------------------------------------------------------------------------

def serve(at, answer, tls=None):
    """A web at at: answer(connection) to each request."""
    server = socket.create_server(at)

    def one(c):
        with contextlib.suppress(OSError):
            with (tls.wrap_socket(c, server_side=True) if tls else c) as c:
                c.recv(65536)
                answer(c)

    def loop():
        while True:
            threading.Thread(target=one, args=(server.accept()[0],), daemon=True).start()
    threading.Thread(target=loop, daemon=True).start()


INFO = b'{"product_name": "LiteBeam 5AC"}'


def whole(c):
    c.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: %d\r\n\r\n%s" % (len(INFO), INFO))


def late(c):
    """Whole after 7 s: less than a read waits."""
    time.sleep(7)
    whole(c)


def endless(start):
    """A web that begins with start and goes on with a byte every 2 s, for ever."""
    def answer(c):
        c.sendall(start)
        while True:
            c.sendall(b"a")
            time.sleep(2)
    return answer


in_body, in_header = endless(b"HTTP/1.1 200 OK\r\n\r\n"), endless(b"HTTP/1.1 200 OK\r\nX: ")


# -- the program ---------------------------------------------------------------------------

Run = collections.namedtuple("Run", "code out err")


def start(*command, lang="es", data=XDG):
    return subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                            encoding="utf-8", env=dict(os.environ, AIROS_LANG=lang,
                                                      XDG_DATA_HOME=data, PYTHONUTF8="1"))


def end(p, seconds=60.0):
    """What a program said and its exit code (None if it had to be killed)."""
    try:
        out, err = p.communicate(timeout=seconds)
        return Run(p.returncode, out, err)
    except subprocess.TimeoutExpired:
        p.kill()
        return Run(None, *p.communicate())


def run(*args, **kw):
    return end(start(*TUI_CMD, *args, **kw))


def run_here(*args):
    """The same of the Python one in this process, where a suite can change what it uses."""
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = T.main(list(args))
    return Run(code, out.getvalue(), err.getvalue())


def together(*runs):
    """Several at the same time (each one, its arguments and its language)."""
    return [end(p) for p in [start(*TUI_CMD, *args, lang=lang) for args, lang in runs]]


def devices(r):
    try:
        return {d["ip"]: d for d in json.loads(r.out)}
    except ValueError:
        return {}


def causes(text):
    """Which of the causes of no answer that text names (in the language of now)."""
    hints = [*tr(T.NOBODY_HINT).split("\n"), tr(T.ACTIVE_HINT).partition("{")[0]]
    return [h for h in hints if h in text]


tid = there(threading.get_native_id)
ip("link set lo up", *(line for a, b in (("v0", "v1"), ("w0", "w1")) for line in (
    f"link add {a} type veth peer name {b} netns {tid}", f"link set {a} up")))
there(ip, "link set lo up", f"addr add {ANTENNA}/29 dev v1", "link set v1 up", "link set w1 up")
for name in ("v1", "w1"):
    there(hear, name)
there(antenna)
there(announce)
near = []
for name in ("v0", "w0"):
    near.append(socket.socket(socket.AF_PACKET, socket.SOCK_RAW))
    near[-1].bind((name, 0))
links = subprocess.run(["ip", "-br", "link"], capture_output=True, text=True).stdout
check("isolated namespace: only lo and this end of the links",
      sorted(line.split()[0].split("@")[0] for line in links.splitlines()) == ["lo", "v0", "w0"],
      links)

# The slowest first, while the rest goes on (it is all on lo): webs that never end their answer
# and slow ones, beside an antenna.
cert, key = os.path.join(XDG, "c.pem"), os.path.join(XDG, "k.pem")
os.makedirs(XDG, exist_ok=True)
subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", key,
                "-out", cert, "-days", "1", "-subj", "/CN=airos"], check=True, capture_output=True)
tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
tls.load_cert_chain(cert, key)
serve(("127.0.0.2", 80), whole)
NEVER = {"in its body": "http://127.0.0.3:80", "in a header": "http://127.0.0.4:80",
         "over TLS": "https://127.0.0.5:443"}
serve(("127.0.0.3", 80), in_body)
serve(("127.0.0.4", 80), in_header)
serve(("127.0.0.5", 443), in_body, tls)
serve(("127.0.0.6", 80), late)
serve(("127.0.0.7", 443), late, tls)
slow_data = os.path.join(XDG, "slow")
slow = start(*TUI_CMD, "--active-scan", "--target", "127.0.0.0/28", "--timeout", "0", "--debug",
             "--json", data=slow_data)
# (and from the Python one's library, to see what it leaves behind)
threads = None if RUST_TUI else start(
    sys.executable, "-c", f"import sys, threading; sys.path.insert(0, {ROOT!r})\n"
    "from airos_tui.device.discovery import active_scan\n"
    "active_scan('127.0.0.3', [80], interfaces=[])\n"
    "print([t.name for t in threading.enumerate()])")
slow_ends = time.monotonic() + 60

here = []                                          # (this computer's addresses asked for a web)
serve(("", WEB), lambda c: here.append(c.getsockname()[0]))
try:
    if not RUST_TUI:
        print("=== this computer's addresses ===")
        many = [f"10.9.{n}.1/24" for n in range(60)]
        give(w0=many, v0=["10.0.0.5/30", "192.168.1.2/29 label v0:x", "192.168.1.3/29"])
        v0, w0 = socket.if_nametoindex("v0"), socket.if_nametoindex("w0")
        check("every one of each interface, with its netmask: by interface, and as the kernel has "
              "them",
              T.local_ipv4() == [(v0, "v0", "10.0.0.5", "255.255.255.252"),
                                 (v0, "v0", "192.168.1.2", "255.255.255.248"),
                                 (v0, "v0", "192.168.1.3", "255.255.255.248")]
              + [(w0, "w0", a.partition("/")[0], "255.255.255.0") for a in many],
              str(T.local_ipv4()[:5]))

    print("=== two networks on one interface ===")
    give(v0=["10.0.0.5/30", "192.168.1.2/29"])
    asked()
    scan = ("--active-scan", "--ports", str(WEB), "--timeout", "1.5", "--listen", "0")
    r = run(*scan)
    queries, webs = asked()
    first, second = (("v1", a, "255.255.255.255") for a in ("10.0.0.5", "192.168.1.2"))
    check("the active search asks the addresses of both: one and five",
          tr(ASKING, count=6, ports=WEB) in r.err and webs == {
              "10.0.0.6", "192.168.1.1", "192.168.1.3", "192.168.1.4", ANTENNA, "192.168.1.6"},
          str(sorted(webs)) + r.err)
    check("  and lists the antenna of the second one, with all that found it", r.code == 0
          and ANTENNA in r.out and f"Ubiquiti, web http:{WEB}, ARP" in r.out, r.out + r.err)
    check("Ubiquiti discovery asks on both: as many queries from each address, and no other",
          set(queries) == {first, second} and queries[first] == queries[second], str(queries))

    print("=== two addresses of one network ===")
    give(v0=["10.0.0.5/30", "192.168.1.2/29", "192.168.1.3/29"])
    r = run(*scan)
    queries, webs = asked()
    check("queries from the first one only", set(queries) == {first, second}
          and queries[first] == queries[second], str(queries))
    check("  and neither is asked for its web", tr(ASKING, count=5, ports=WEB) in r.err
          and webs == {"10.0.0.6", "192.168.1.1", "192.168.1.4", ANTENNA, "192.168.1.6"}
          and not here, str((sorted(webs), here)) + r.err)

    print("=== one of them as the target ===")
    for target in ("192.168.1.0/29", "192.168.1.7"):
        r = run("--discover", "--target", target, "--timeout", "0.5", "--json")
        queries, webs = asked()
        check(f"{target}: queries from this computer's address there only, and its antenna",
              set(queries) == {second} and list(devices(r)) == [ANTENNA],
              str(queries) + r.out + r.err)
    give(v0=["192.168.7.5/16", "192.168.1.2/24"])
    r = run("--discover", "--target", "192.168.1.0/24", "--timeout", "0.5", "--json")
    queries, webs = asked()
    check("  inside a wider one of the same interface: not from the address in the wider one",
          set(queries) == {second} and list(devices(r)) == [ANTENNA],
          str(queries) + r.out + r.err)

    print("=== two interfaces on one network ===")
    give(v0=["192.168.1.2/29"], w0=["192.168.1.4/29"])
    r = run("--discover", "--timeout", "1.5", "--listen", "0", "--json")
    queries, webs = asked()
    other = ("w1", "192.168.1.4", "255.255.255.255")
    check("queries through each one, as many", set(queries) == {second, other}
          and queries[second] == queries[other] and list(devices(r)) == [ANTENNA],
          str(queries) + r.out + r.err)

    print("=== an address with a label ===")
    give(v0=["10.0.0.5/30", "192.168.1.2/29 label v0:x"])
    found = [devices(run(*args, "--json")).get(ANTENNA, {}) for args in (
        ("--discover", "--timeout", "0.5", "--listen", "0"),
        ("--active-scan", "--target", ANTENNA, "--ports", str(WEB), "--timeout", "0"))]
    check("the antenna's interface is named without it, by both searches",
          [(d.get("protocols"), d.get("interface")) for d in found]
          == [(["ubnt"], "v0"), (["web", "arp"], "v0")], str(found))

    print("=== networks that the active search leaves out ===")
    give(v0=["192.168.1.2/29", "172.16.0.1/16", "10.9.9.9/32"])
    asked()
    r = run(*scan)
    queries, webs = asked()
    left_out = tr("Your network {range} ({count} addresses) is left out: the active search asks a "
                  "/22 at most. Search a part of it, for example {part}.", range="172.16.0.0/16",
                  count=65536, part="172.16.0.0/24")
    check("a second one of a /16, with its note, and one of a /32: neither is asked",
          tr(ASKING, count=5, ports=WEB) in r.err and r.err.count(left_out) == 1
          and "10.9.9.9" not in r.err and webs == {
              "192.168.1.1", "192.168.1.3", "192.168.1.4", ANTENNA, "192.168.1.6"},
          str(sorted(webs)) + r.err)

    print("=== no IPv4 address ===")
    give()
    asked()
    both = ("en", "es")
    announcing.set()
    heard = ("--discover", "--timeout", "0.3", "--listen", "2")
    runs = together(*((heard + more, lang) for lang in both for more in ((), ("--json",))))
    announcing.clear()
    for lang, table, data in zip(both, runs[::2], runs[1::2]):
        T.set_language(lang)
        check(f"{lang}: it says so, and lists the antenna that announces itself with CDP",
              table.code == 0 and table.err.count(NO_IPV4[lang]) == 1 and not causes(table.err)
              and "AP-North-Tower" in table.out and "192.168.1.20" in table.out,
              table.out + table.err)
        check("  with --json too: only that, on standard error", data.code == 0
              and data.err == NO_IPV4[lang] + "\n" and devices(data).get("192.168.1.20", {}).get(
                  "protocols") == ["cdp"], data.out + data.err)
    runs = together(*((("--active-scan", "--timeout", "0.3", "--listen", "1"), lang)
                      for lang in both))
    for lang, r in zip(both, runs):
        T.set_language(lang)
        mine = tr("your networks")
        check(f"{lang}: nobody announces itself: no causes, nor a count of no addresses; exit "
              "code 1", r == Run(1, "", "\n".join((
                  NO_IPV4[lang], tr(LOOKING, where=mine, seconds="0.3"),
                  tr(LISTENING, ifaces="v0, w0", seconds="1"), tr(NOBODY, where=mine),
                  tr(NOT_HEARD))) + "\n"), str(r))
    if not RUST_TUI:
        asked()
        T.DISCOVERY_SECONDS = 0.3
        for lang in both:
            T.set_language(lang)
            ui = FakeUI([("menu", "a"), ("input", ""), ("input", "80"), ("menu", None)])
            T.discovery_screen(ui)
            lists = [text for kind, _, text in ui.log if kind == "menu"]
            check(f"{lang}: the discovery screen says it, without the causes", len(lists) == 2
                  and all(text == tr(NOBODY, where=tr("your networks")) + "\n\n" + NO_IPV4[lang]
                          for text in lists), str(lists))
            check("  and its active search, that asks nothing", [
                x for x in ui.log if x[0] == "msgbox"] == [
                    ("msgbox", tr("Active search"), NO_IPV4[lang])] and not ui.gauges, str(ui.log))
        check("  nor does the screen", asked() == ({}, set()))

        def arrives():                                 # (while the list is on the screen)
            give(v0=["192.168.1.2/29"])
            return "a"
        ui = FakeUI([("menu", arrives), ("input", None), ("menu", "r"), ("menu", None)])
        T.discovery_screen(ui)
        lists = [(NO_IPV4["es"] in text, bool(causes(text)), len(items)) for (_, _, text), (
            _, items, _) in zip([x for x in ui.log if x[0] == "menu"], ui.menus)]
        check("  an address that arrives later: the list says the same until it searches again, "
              "and then there is the antenna",
              lists == [(True, False, 3)] * 2 + [(False, False, 4)], str(lists))
    give()

    print("=== no IPv4 address: targets that need none, or are not valid ===")
    srv = S.make_server(8, 18501, mgmt_ip="127.0.0.60", discovery_port=10001)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    targets = ("127.0.0.1", "localhost", "127.0.0.0/30")
    runs = together(*((("--discover", "--target", t, "--timeout", "1", "--json"), "es")
                      for t in targets))
    check("127.0.0.1, its name and its range: searched, with nothing else to say",
          [(r.code, r.err, list(devices(r))) for r in runs] == [(0, "", ["127.0.0.60"])] * 3,
          str(runs))
    if not RUST_TUI:
        ui = FakeUI([("menu", None)])
        T.discovery_screen(ui, "127.0.0.9")
        check("  and on the screen: there, no answer is for the usual causes",
              NO_IPV4["es"] not in ui.log[-1][2] and len(causes(ui.log[-1][2])) == 5, str(ui.log))
    big = {way: tr(text, range="10.0.0.0/8", count=2 ** 24, most=1024) for way, text in (
        ("--discover", "{range} has {count} addresses: outside your networks discovery asks them "
                       "one by one, {most} at most (a /22). Search a smaller range."),
        ("--active-scan", "{range} has {count} addresses: the active search asks them one by one, "
                          "{most} at most (a /22). Search a smaller range."))}
    bad = tr('"{target}" is not an IP or a name that can be resolved.', target="bad..name")
    runs = together(*(((way, "--target", t), "es") for way in big
                      for t in ("10.0.0.0/8", "bad..name")))
    check("a range too big, or what is no address: only that, and exit code 2",
          runs == [Run(2, "", said + "\n") for way in big for said in (big[way], bad)], str(runs))

    if not RUST_TUI:
        print("=== the addresses cannot be read ===")

        def unreadable():
            raise OSError("not in this test")
        names, socket.if_nameindex = socket.if_nameindex, unreadable
        try:
            r = run_here("--active-scan", "--timeout", "0.3", "--listen", "0")
            give(v0=["192.168.1.2/29"])
            ip("route add default dev v0")
            asked()
            plain = run_here("--discover", "--timeout", "0.5", "--listen", "0", "--json")
        finally:
            socket.if_nameindex = names
        ioctl = fcntl.ioctl

        def no_netmask(fd, code, arg):             # (as with a label that is no interface's name)
            if code == 0x891B:
                raise OSError("not in this test")
            return ioctl(fd, code, arg)
        fcntl.ioctl = no_netmask
        try:
            unplaced = (T.local_ipv4(), T.no_address_for(T.BROADCAST))
        finally:
            fcntl.ioctl = ioctl
        mine = tr("your networks")
        check("the usual search and its causes, without saying that there is none",
              r == Run(1, "", "\n".join((
                  tr(LOOKING, where=mine, seconds="0.3"), tr(ASKING, count=0, ports="443, 80"),
                  tr(NOBODY, where=mine), tr(T.NOBODY_HINT))) + "\n"), str(r))
        queries, _ = asked()
        check("  a plain broadcast, where the default route says", set(queries) == {second}
              and list(devices(plain)) == [ANTENNA], str(queries) + plain.out + plain.err)
        check("  nor is there none when its label is no interface's name", unplaced == ([], False),
              str(unplaced))

    print("=== an address whose label is no interface's name: they cannot be read ===")
    give(v0=["192.168.1.2/29 label v0x"])
    r = run("--active-scan", "--timeout", "0.3", "--listen", "0")
    mine = tr("your networks")
    check("the usual search and its causes, without saying that there is no address",
          r == Run(1, "", "\n".join((
              tr(LOOKING, where=mine, seconds="0.3"), tr(ASKING, count=0, ports="443, 80"),
              tr(NOBODY, where=mine), tr(T.NOBODY_HINT))) + "\n"), str(r))
    ip("route add default dev v0")
    asked()
    r = run("--discover", "--timeout", "0.5", "--listen", "0", "--json")
    queries, _ = asked()
    check("  a plain broadcast, where the default route says", set(queries) == {second}
          and list(devices(r)) == [ANTENNA], str(queries) + r.out + r.err)
finally:
    print("=== webs that never end their answer ===")
    r = end(slow, max(0.0, slow_ends - time.monotonic()))
    left = threads and end(threads, max(0.0, slow_ends - time.monotonic()))
found = devices(r)
check("the search ends by itself, with the antenna beside them", r.code == 0
      and "127.0.0.2" in found, str(r))
check("  and those that take 7 s, over HTTP and over HTTPS", sorted(found) == [
    "127.0.0.2", "127.0.0.6", "127.0.0.7"], str(sorted(found)))
log = open(os.path.join(slow_data, "airos-tui", "debug.log"), encoding="utf-8").read()
for which, url in NEVER.items():
    given_up = re.findall(rf"GET {re.escape(url)}/\S* → (\w+): .*\((\d+\.\d+) s\)", log)
    check(f"{which}: given up 15 s after its connection opened, asked again, and given up",
          [kind for kind, _ in given_up] == ["TimeoutError"] * 2
          and all(15 <= float(seconds) < 23 for _, seconds in given_up),
          str(given_up))
if threads:
    check("no thread is left waiting for them", left == Run(0, "['MainThread']\n", ""), str(left))

srv.cluster.shutdown()
shutil.rmtree(XDG, ignore_errors=True)
print("FAILURES:", fails if fails else "none")
sys.exit(1 if fails else 0)
