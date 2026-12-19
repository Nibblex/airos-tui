"""Real CDP and LLDP in an isolated network namespace (unshare -rn, no sudo): the simulator
sends its announcements through one veth interface and airos_tui --discover listens on the
other, together with Ubiquiti discovery on 127.0.0.1. And the active search through real ARP:
another veth pair, with its other end and a simulator in a namespace of their own. Nothing goes
out to your networks: in these namespaces there are only lo and the veth pairs.

With AIROS_TUI_BIN it checks the Rust program that it names, in the place of the Python one
(E02-REQ-49), and more of it: that no device is listed twice, the multicast groups that it joins
while it listens, with no promiscuous mode, how long it listens and how Ctrl+C ends it, the
interface of what it hears, and what it asks on two links, as the Python does. With either, the
active search asks every address of its link but this computer's, and leaves out a network that is
too big, which it says."""
import contextlib
import json
import os
import shutil
import signal
import socket
import subprocess
import sys
import threading
import time

if os.environ.get("AIROS_NETNS") != "1":          # start again inside the isolated namespace
    os.environ["AIROS_NETNS"] = "1"
    os.execvp("unshare", ["unshare", "-rn", sys.executable, os.path.abspath(__file__)])

from _common import (check, fails, program, python_sim_only, ROOT, SIM_CMD,  # noqa: E402
                     stop_process, suite, TUI)
PYTHON_TUI = [sys.executable, TUI]
TUI_CMD = program()
RUST_TUI = TUI_CMD != PYTHON_TUI
T, S, XDG = suite("netns")
tr = T.tr

# What --discover says while it listens for CDP and LLDP (a msgid: tr(LISTENING, ...))
LISTENING = ("Listening for CDP and LLDP announcements on {ifaces} for {seconds} s (they are "
             "sent about once a minute; Ctrl+C to stop earlier)…")

for cmd in (["ip", "link", "set", "lo", "up"], ["ip", "link", "add", "v0", "type", "veth", "peer",
                                                "name", "v1"],
            ["ip", "link", "set", "v0", "up"], ["ip", "link", "set", "v1", "up"]):
    subprocess.run(cmd, check=True)
links = subprocess.run(["ip", "-br", "link"], capture_output=True, text=True).stdout
check("isolated namespace: only lo and the veth pair",
      sorted(line.split()[0].split("@")[0] for line in links.splitlines()) == ["lo", "v0", "v1"],
      links)

srv = S.make_server(8, 18501, restart=0.3, mgmt_ip="127.0.0.60", discovery_port=10001,
                    announce="v1", announce_every=0.5)
threading.Thread(target=srv.serve_forever, daemon=True).start()
dev = srv.dev
with dev.lock:
    dev.running["discovery.cdp.status"] = "enabled"       # airOS 8 comes with CDP off

SWITCH = bytes.fromhex("00163E112233")                    # another device on the link: CDP only
sw = socket.socket(socket.AF_PACKET, socket.SOCK_RAW)
sw.bind(("v1", 0))


def switch_loop():
    while True:
        sw.send(S.cdp_frame(SWITCH, "switch-1", ["10.0.0.2"], "Gi0/1",
                            "Cisco IOS Software", "cisco WS-C2960"))
        time.sleep(0.5)


threading.Thread(target=switch_loop, daemon=True).start()


def search(*extra):
    return subprocess.run([*TUI_CMD, "--discover", "--target", "127.0.0.1",
                           "--timeout", "1", *extra], capture_output=True, text=True, timeout=60)


def devices(r):
    try:
        return {d["ip"]: d for d in json.loads(r.stdout)}
    except ValueError:
        return {}


print("=== the three protocols ===")
r = search("--listen", "3", "--json")
found = devices(r)
ap = found.get("127.0.0.60", {})
check("the antenna, by all three", ap.get("protocols") == ["ubnt", "cdp", "lldp"],
      r.stdout + r.stderr)
check("with the discovery data", ap.get("airos") == "8.7.19"
      and ap.get("essid") == "North-Tower" and ap.get("hostname") == "AP-North-Tower", str(ap))
check("the switch (only CDP, not airOS) is not listed", "10.0.0.2" not in found,
      str(list(found)))
check("one device (what is sent through v1 is not counted twice)", len(found) == 1,
      str(list(found)))
if RUST_TUI:
    listed = [d["mac"] for d in json.loads(r.stdout or "[]")]
    check("no device is in its list twice", len(listed) == len(set(listed)) == 1, r.stdout)
r = search("--listen", "3")
first = r.stdout.splitlines()[0] if r.stdout else ""
listening = [line for line in r.stderr.splitlines()
             if line.startswith(tr(LISTENING).partition("{")[0])]
check('table with "Found by"', first.rstrip().endswith(tr("Found by"))
      and "Ubiquiti, CDP, LLDP" in r.stdout, r.stdout)
# (the part of that message after {ifaces}: " for 3 s (they are sent about once a minute...)…")
check("says where and for how long it listens", listening and "v0" in listening[0]
      and "v1" in listening[0]
      and tr(LISTENING).partition("{ifaces}")[2].format(seconds=3) in listening[0], r.stderr)

if RUST_TUI:
    print("=== while it listens: the four groups on each interface but lo, none promiscuous ===")
    # (a veth filters nothing: its frames arrive there with no group joined)
    GROUPS = {"0180c200000e", "0180c2000003", "0180c2000000", "01000ccccccc"}

    def joined():
        """The groups of CDP and LLDP that are joined on each interface, of those with any."""
        out = {}
        for line in open("/proc/net/dev_mcast", encoding="ascii"):
            _index, name, _users, _gusers, address = line.split()
            if address in GROUPS:
                out.setdefault(name, set()).add(address)
        return out

    def listener(*args):
        """The program, once it says that it listens (it has joined by then), and that line."""
        p, said = subprocess.Popen([*TUI_CMD, "--discover", *args], stdout=subprocess.PIPE,
                                   stderr=subprocess.PIPE, text=True), ""
        for said in p.stderr:
            if said.startswith(tr(LISTENING).partition("{")[0]):
                break
        return p, said

    before = joined()
    p, said = listener("--target", "127.0.0.1", "--timeout", "1", "--listen", "5")
    during = joined()
    details = json.loads(subprocess.run(["ip", "-j", "-d", "link"], capture_output=True, text=True,
                                        check=True).stdout)
    running = p.poll() is None
    p.communicate(timeout=60)
    check("it was listening", running and tr(LISTENING).partition("{")[0] in said, said)
    check("no group joined before it", before == {}, str(before))
    check("the four groups, on v0 and v1 alone", during == {"v0": GROUPS, "v1": GROUPS},
          str(during))
    check("no interface is promiscuous", len(details) == 3
          and all(link["promiscuity"] == 0 for link in details),
          str({link["ifname"]: link["promiscuity"] for link in details}))

    print("=== how long it listens, and Ctrl+C ===")
    p, said = listener()
    p.kill()
    p.communicate()
    check("with no target and no --listen, 65 s",
          "v0" in said and "v1" in said
          and tr(LISTENING).partition("{ifaces}")[2].format(seconds=65) in said, said)
    # (as from a terminal, also when this runs in the background of a script, which ignores it)
    signal.signal(signal.SIGINT, signal.default_int_handler)
    p, said = listener("--target", "127.0.0.1", "--timeout", "1", "--listen", "600")
    ear = socket.socket(socket.AF_PACKET, socket.SOCK_RAW)
    ear.bind(("v0", 3))                           # (every frame that comes from now on)
    ear.settimeout(60)
    rounds, late = {"cdp": 0, "lldp": 0}, time.monotonic() + 60
    while min(rounds.values()) < 3 and time.monotonic() < late:
        info = T.parse_neighbor_frame(ear.recv(65535))
        if info and info["hostname"] == "AP-North-Tower":
            rounds[info["protocols"][0]] += 1
    ear.close()
    running = p.poll() is None
    p.send_signal(signal.SIGINT)
    out, err = p.communicate(timeout=60)
    check("three rounds of announcements came", min(rounds.values()) >= 3, str(rounds))
    check("Ctrl+C ends 600 s of listening, with the list", running and p.returncode == 0
          and len(out.splitlines()) == 2 and "Ubiquiti, CDP, LLDP" in out
          and tr("Interrupted: showing what was found so far.") in err,
          f"{p.returncode} {out}{err}")

print("=== without Ubiquiti discovery, CDP and LLDP find it all the same ===")
with dev.lock:
    dev.running["discovery.status"] = "disabled"
r = search("--listen", "3", "--json")
ap = devices(r).get("127.0.0.60", {})
check("only by CDP and LLDP, with its IP and its version", ap.get("protocols") == ["cdp", "lldp"]
      and ap.get("airos") == "8.7.19" and ap.get("hostname") == "AP-North-Tower", str(ap))
if RUST_TUI:
    check("on the interface where it was heard", ap.get("interface") == "v0", str(ap))

print("=== with CDP and LLDP off, only Ubiquiti ===")
with dev.lock:
    dev.running.update({"discovery.status": "enabled", "discovery.cdp.status": "disabled",
                        "discovery.lldp.status": "disabled"})
r = search("--listen", "2", "--json")
ap = devices(r).get("127.0.0.60", {})
check("only Ubiquiti", ap.get("protocols") == ["ubnt"], str(ap))

print("=== a device that announces control characters, which a terminal obeys ===")
ODD, ODD_MAC = "a\x1b[2Jb\rc\nd", bytes.fromhex("00163E445566")
odd_frame = S.lldp_frame(ODD_MAC, ODD_MAC, ODD, ODD, f"{ODD}\r\n{S.FIRMWARE[8]}", ["10.0.0.9"])
odd_over = threading.Event()


def odd_loop():
    while not odd_over.wait(0.5):
        sw.send(odd_frame)


odd_thread = threading.Thread(target=odd_loop, daemon=True)
odd_thread.start()
r = search("--listen", "3")
odd_over.set()
odd_thread.join()
rows = r.stdout.splitlines()
check("one row for it, with a space in the place of each, and its version", len(rows) == 3
      and [row.startswith("10.0.0.9 ") and "  a [2Jb c d  " in row and "airOS 8.7.19" in row
           for row in rows].count(True) == 1
      and r.stdout.replace("\n", "").isprintable(), repr(r.stdout))

print("=== --listen 0: it searches without listening ===")
r = search("--listen", "0")
check("it does not listen", tr(LISTENING).partition("{")[0] not in r.stderr
      and r.returncode == 0 and tr("Found by") in r.stdout, r.stderr)

print("=== the simulator from the command line (--announce) ===")
with dev.lock:          # both simulators have the same MAC: only the second one must be heard
    dev.running["discovery.status"] = "disabled"
p = subprocess.Popen([*SIM_CMD, "--port", "18502", "--mgmt-ip", "127.0.0.61",
                      "--announce", "v1", "--announce-every", "0.5", "--lang", "es"],
                     stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
time.sleep(1.5)
try:
    r = search("--listen", "2", "--json")
    other = devices(r).get("127.0.0.61", {})
    check("its LLDP announcements arrive (CDP is off by default)",
          other.get("protocols") == ["lldp"] and other.get("airos") == "8.7.19",
          r.stdout + r.stderr)
finally:
    stop_process(p)

print("=== the active search through a link of its own: its web, and its MAC by real ARP ===")
if python_sim_only("test_neighbors_netns: the simulator as a library, at 10.77.0.5"):
    # Another veth pair: a1 goes to a namespace of its own, with 10.77.0.5/29 and an airOS 8
    # simulator there (started as a library: its command only takes 127.0.0.0/8 addresses, so as
    # not to be on a real network); from this one (a0, 10.77.0.1/29) it is reached as on a real
    # network, through ARP, and nothing else answers on that link.
    subprocess.run(["ip", "link", "add", "a0", "type", "veth", "peer", "name", "a1"], check=True)
    a1_mac = json.loads(subprocess.run(["ip", "-j", "link", "show", "a1"], capture_output=True,
                                      text=True, check=True).stdout)[0]["address"].upper()
    peer = subprocess.Popen(["unshare", "-n", "sh", "-c",
                             "while ! ip link show a1 >/dev/null 2>&1; do sleep 0.1; done; "
                             "ip link set lo up && ip addr add 10.77.0.5/29 dev a1 && "
                             f"ip link set a1 up && exec {sys.executable} -c '"
                             f"import sys; sys.path.insert(0, {json.dumps(ROOT)}); "
                             "import airos_simulator as S; "
                             "S.make_server(8, 18503, mgmt_ip=\"10.77.0.5\").serve_forever()'"],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        end_wait = time.time() + 10      # (moved before it has its namespace, a1 would stay here)
        while (os.readlink(f"/proc/{peer.pid}/ns/net") == os.readlink("/proc/self/ns/net")
               and time.time() < end_wait):
            time.sleep(0.05)
        subprocess.run(["ip", "link", "set", "a1", "netns", str(peer.pid)], check=True)
        for cmd in (["ip", "addr", "add", "10.77.0.1/29", "dev", "a0"], ["ip", "link", "set", "a0",
                                                                          "up"]):
            subprocess.run(cmd, check=True)
        end_wait = time.time() + 15
        while time.time() < end_wait:
            try:
                socket.create_connection(("10.77.0.5", 18503), timeout=0.5).close()
                break
            except OSError:
                time.sleep(0.2)
        # What it asks: whom ARP looks for through that link and v0's and, of those that it knows
        # and of this computer itself, where the packets to that port go
        wire = socket.socket(socket.AF_PACKET, socket.SOCK_DGRAM, socket.htons(0x0003))
        wire.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 1 << 22)

        def active(*args):
            """The active search of the program, with its answer and the addresses that it asked."""
            wire.setblocking(False)
            with contextlib.suppress(BlockingIOError):
                while True:
                    wire.recv(2048)               # (what came before it)
            r = subprocess.run([*TUI_CMD, "--active-scan", "--ports", "18503", "--timeout", "1",
                                *args], capture_output=True, text=True, timeout=60)
            asked = set()
            with contextlib.suppress(BlockingIOError):
                while True:
                    packet, where = wire.recvfrom(2048)
                    if where[0] in ("a0", "v0") and where[1] == 0x0806 and packet[6:8] == b"\0\x01":
                        if where[2] == socket.PACKET_OUTGOING:
                            asked.add(socket.inet_ntoa(packet[24:28]))
                    elif where[1] == 0x0800 and packet[9] == 6 and packet[22:24] == b"\x48\x47":
                        asked.add(socket.inet_ntoa(packet[16:20]))
            return r, asked

        r, asked = active("--target", "10.77.0.0/29", "--json")
        seen = devices(r)
        ant = seen.get("10.77.0.5", {})
        check("the antenna through that link, by its web (airOS 8), with the MAC ARP gave (a1's), "
              "on a0; nothing else on the link", list(seen) == ["10.77.0.5"]
              and (ant.get("web") or {}).get("airos") == "8"
              and {"web", "arp"} <= set(ant.get("protocols") or ()) and ant.get("mac") == a1_mac
              and ant.get("interface") == "a0", r.stdout + r.stderr)
        check("it asks every address of that network but this computer's own",
              asked == {f"10.77.0.{n}" for n in range(2, 7)}, str(sorted(asked)))

        print("=== the active search with no target: a network too big is left out ===")
        subprocess.run(["ip", "addr", "add", "10.78.0.1/16", "dev", "v0"], check=True)
        r, asked = active("--listen", "0")
        _, seen_there = active("--target", "10.78.0.0/30")
        subprocess.run(["ip", "addr", "del", "10.78.0.1/16", "dev", "v0"], check=True)
        lines = r.stderr.splitlines()
        left_out = tr("Your network {range} ({count} addresses) is left out: the active search "
                      "asks a /22 at most. Search a part of it, for example {part}.",
                      range="10.78.0.0/16", count=65536, part="10.78.0.0/24")
        rows = r.stdout.splitlines()
        check("it says so, once it has searched and before what it found", left_out in lines
              and 0 < lines.index(left_out) < lines.index(tr("{count} device(s).", count=1)),
              r.stderr)
        check("the antenna of the other one, by its web and by ARP", r.returncode == 0
              and len(rows) == 2 and rows[1].startswith("10.77.0.5 ")
              and rows[1].endswith("web http:18503, ARP"), r.stdout)
        check("who is asked there would be seen", seen_there == {"10.78.0.2"}, str(seen_there))
        check("nobody is asked in the one left out",
              asked == {f"10.77.0.{n}" for n in range(2, 7)}, str(sorted(asked)))
        wire.close()
    finally:
        peer.terminate()
        peer.wait(timeout=10)

if RUST_TUI:
    print("=== every network: one query through each link, from its end's first address ===")
    for cmd in ("link add w0 type veth peer name w1", "link set w0 up", "link set w1 up",
                "addr add 10.77.1.1/24 dev v0", "addr add 10.77.1.2/24 dev v0",
                "addr add 10.77.2.1/24 dev w0"):
        subprocess.run(["ip", *cmd.split()], check=True)
    ends = []                                     # (the other ends, which have no address)
    for name in ("v1", "w1"):
        end = socket.socket(socket.AF_PACKET, socket.SOCK_DGRAM, socket.htons(0x0800))
        end.bind((name, 0x0800))
        end.setblocking(False)
        ends.append((name, end))

    def asked():
        """The UDP datagrams to discovery's port that came to each end since the last time: the
        end, where each one is from and to, and its bytes."""
        out = []
        for name, end in ends:
            while True:
                try:
                    packet, where = end.recvfrom(2048)
                except BlockingIOError:
                    break
                port = int.from_bytes(packet[22:24], "big")
                if where[2] != socket.PACKET_OUTGOING and packet[9] == 17 and port == 10001:
                    out.append((name, socket.inet_ntoa(packet[12:16]),
                                socket.inet_ntoa(packet[16:20]), packet[28:].hex()))
        return out

    queries = [("v1", "10.77.1.1", "255.255.255.255", "01000000"),
               ("w1", "10.77.2.1", "255.255.255.255", "01000000")]

    def asks(expected, *args):
        """Whether each program, with those arguments, sends those queries and finds nobody."""
        asked()
        for which, cmd in (("the Rust program", TUI_CMD), ("the Python one", PYTHON_TUI)):
            r = subprocess.run([*cmd, "--discover", "--listen", "0", "--timeout", "0.5", *args],
                               capture_output=True, text=True, timeout=60)
            sent = asked()                        # (a veth delivers before its sender goes on)
            check(which, r.returncode == 1 and sent == expected, f"{sent} {r.stderr}")

    asks(queries)
    print("=== a network of its own: through its link alone, and through no other without it ===")
    asks(queries[:1], "--target", "10.77.1.0/24")
    for cmd in ("route add default via 10.77.2.2 dev w0", "link set v0 down"):
        subprocess.run(["ip", *cmd.split()], check=True)
    asks([], "--target", "10.77.1.0/24")
    for _name, end in ends:
        end.close()

srv.cluster.shutdown()
shutil.rmtree(XDG, ignore_errors=True)
print("FAILURES:", fails if fails else "none")
sys.exit(1 if fails else 0)
