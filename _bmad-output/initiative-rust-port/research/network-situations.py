#!/usr/bin/env python3
"""usage: field.py CASE: one situation of a real network, in a namespace of its own, with both programs.

As E02's retrospective ran it (2026-12-19); E02's stories 13 and 14 make tests of its first three."""
import os
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[os.pardir] * 3))
RUST = [os.environ.get("AIROS_TUI_BIN") or os.path.join(ROOT, "rust/target/debug/airos-tui")]
PYTHON = [sys.executable, "-m", "airos_tui"]
CASE = sys.argv[1]

if os.environ.get("FIELD") != "1":
    os.environ["FIELD"] = "1"
    os.execvp("unshare", ["unshare", "-rn", sys.executable, os.path.abspath(__file__), *sys.argv[1:]])


def ip(*args):
    subprocess.run(["ip", *args], check=True)


ip("link", "set", "lo", "up")
signal.signal(signal.SIGINT, signal.default_int_handler)     # (a shell's background ignores it, and a child inherits it)


def program(name, command, args, interrupt=None, limit=60):
    data = tempfile.mkdtemp(prefix="airos-tui-field-")
    env = {k: v for k, v in os.environ.items() if not k.startswith(("AIROS_", "LC_", "LANG"))}
    started = time.monotonic()
    p = subprocess.Popen([*command, *args], cwd=ROOT, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                         env={**env, "AIROS_LANG": "en", "XDG_DATA_HOME": data, "PYTHONUTF8": "1"})
    if interrupt:
        time.sleep(interrupt)
        p.send_signal(signal.SIGINT)
    try:
        out, err = p.communicate(timeout=limit)
        ended = f"ended with {p.returncode} after {time.monotonic() - started:.1f} s"
    except subprocess.TimeoutExpired:
        ended = f"STILL RUNNING after {limit} s"
        for n in (1, 2, 3):
            asked = time.monotonic()
            p.send_signal(signal.SIGINT)
            try:
                out, err = p.communicate(timeout=20)
                ended += f"; Ctrl+C number {n} ended it with {p.returncode} in {time.monotonic() - asked:.2f} s"
                break
            except subprocess.TimeoutExpired:
                ended += f"; Ctrl+C number {n}: still running 20 s later"
        else:
            p.kill()
            out, err = p.communicate()
    print(f"-- {CASE}, {name}: {ended}\n   out: {out!r:.700}\n   err: {err.replace(data, '<data>')!r:.1100}", flush=True)


def both(*args, **how):
    for name, command in (("Rust", RUST), ("Python", PYTHON)):
        if sys.argv[2:] in ([], [name]):
            program(name, command, args, **how)


def web(at, body):
    server = socket.create_server(at)

    def accept():
        while True:
            c, _ = server.accept()
            threading.Thread(target=body, args=(c,), daemon=True).start()
    threading.Thread(target=accept, daemon=True).start()


def antenna(c):
    with c:
        c.recv(65536)
        data = b'{"product_name": "LiteBeam 5AC"}'
        c.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: %d\r\n\r\n%s" % (len(data), data))


def drip(c):
    """One byte of an answer every 2 s, for ever."""
    try:
        with c:
            c.recv(65536)
            c.sendall(b"HTTP/1.1 200 OK\r\n\r\n")
            while True:
                c.sendall(b" ")
                time.sleep(2)
    except OSError:
        pass


if CASE == "two-networks":                        # an interface with a second address, as one reaches a factory antenna
    ip("link", "add", "v0", "type", "veth", "peer", "name", "v1")
    ip("addr", "add", "10.0.0.5/30", "dev", "v0")
    ip("addr", "add", "192.168.1.2/29", "dev", "v0")
    ip("link", "set", "v0", "up")
    ip("link", "set", "v1", "up")
    both("--active-scan", "--timeout", "0", "--listen", "0", "--ports", "80")
elif CASE == "no-ipv4":                           # a cable with no DHCP
    ip("link", "add", "v0", "type", "veth", "peer", "name", "v1")
    ip("link", "set", "v0", "up")
    ip("link", "set", "v1", "up")
    both("--active-scan", "--timeout", "0", "--listen", "0")
elif CASE == "drip":                              # one web that never ends its answer, beside an antenna
    web(("127.0.0.2", 80), antenna)
    web(("127.0.0.3", 80), drip)
    both("--active-scan", "--target", "127.0.0.0/29", "--timeout", "0", "--ports", "80", limit=20)
elif CASE == "resolving":                         # Ctrl+C as a name is asked for, with the debug log on
    both("--discover", "--target", "antenna.example", "--debug", interrupt=1.5)
elif CASE == "resolving-to-the-end":
    both("--discover", "--target", "antenna.example", "--timeout", "0")
elif CASE == "resolving-slow":                    # the same, with a DNS server that never answers
    ip("link", "add", "d0", "type", "dummy")
    ip("addr", "add", "10.9.9.9/24", "dev", "d0")
    ip("link", "set", "d0", "up")
    ip("route", "add", "default", "dev", "d0")
    both("--discover", "--target", "antenna.example", "--debug", interrupt=3)
