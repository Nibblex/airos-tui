#!/usr/bin/env python3
"""End TLS before a plain web: HTTPS for the tests, with OpenSSL, as the antennas have (E02-REQ-32).

usage: python3 tests/tls_front.py --listen IP:PORT --to IP:PORT --folder DIR
                                  [--min VERSION] [--max VERSION] [--ciphers LIST]
                                  [--key rsa2048|rsa1024|ec] [--no-close-notify]

Each connection to --listen is a TLS one, whose bytes go to a connection of its own to --to: a
simulator, which has no HTTPS, or a test's own web. VERSION is 1.0, 1.1, 1.2 or 1.3; LIST is
OpenSSL's, for TLS 1.2 and older. With --no-close-notify, it closes without saying so in TLS, as
many devices do.

It makes its key and its certificate in DIR, a test's temporary folder, at each run: none is ever in
the repository (INV-4). It listens within 127.0.0.0/8 and sends nowhere else (INV-3).

Its standard output says "listening IP:PORT" once it does (port 0 takes a free one), and then a line
for each handshake: "TLSv1.3 sni=NAME resumed=False", or "failed: REASON". It ends when its standard
input does, so it never outlives the test that started it.
"""
from __future__ import annotations

import argparse
import ipaddress
import os
import select
import socket
import ssl
import subprocess
import sys
import threading
import warnings

VERSIONS = {"1.0": ssl.TLSVersion.TLSv1, "1.1": ssl.TLSVersion.TLSv1_1,
            "1.2": ssl.TLSVersion.TLSv1_2, "1.3": ssl.TLSVersion.TLSv1_3}
KEYS = {"rsa2048": ["rsa:2048"], "rsa1024": ["rsa:1024"],
        "ec": ["ec", "-pkeyopt", "ec_paramgen_curve:prime256v1"]}
PATIENCE = 30       # seconds without a byte, then the connection is left


def address(text: str) -> tuple[str, int]:
    ip, _, port = text.rpartition(":")
    if not ipaddress.IPv4Address(ip).is_loopback:
        raise ValueError(f"{ip} is not within 127.0.0.0/8")
    return ip, int(port)


def context(folder: str, key: str = "rsa2048", low: str = "1.2", high: str = "1.3",
            ciphers: str = "ALL:@SECLEVEL=0") -> ssl.SSLContext:
    """What the front offers, with a key and a certificate that it makes in folder."""
    key_file, cert_file = os.path.join(folder, "front.key"), os.path.join(folder, "front.pem")
    subprocess.run(["openssl", "req", "-x509", "-newkey", *KEYS[key], "-nodes", "-days", "1",
                    "-subj", "/CN=UBNT", "-keyout", key_file, "-out", cert_file],
                   check=True, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                   stderr=subprocess.DEVNULL)
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.set_ciphers(ciphers)             # (before the key: OpenSSL refuses RSA 1024 otherwise)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", DeprecationWarning)      # (TLS 1.0 and 1.1)
        ctx.minimum_version, ctx.maximum_version = VERSIONS[low], VERSIONS[high]
    ctx.load_cert_chain(cert_file, key_file)

    def keep_name(sock, name, _ctx):
        sock.front_name = name
    ctx.sni_callback = keep_name
    return ctx


def say(line: str) -> None:
    print(line, flush=True)


def pump(tls: ssl.SSLSocket, web: socket.socket) -> None:
    """The bytes of both ways, until the web closes or the client does."""
    while True:
        # (what OpenSSL has already read is not in the socket any more)
        ready = [tls] if tls.pending() else select.select([tls, web], [], [], PATIENCE)[0]
        if not ready:
            return
        if tls in ready:
            data = tls.recv(65536)
            if not data:
                return
            web.sendall(data)
        if web in ready:
            data = web.recv(65536)
            if not data:
                return
            tls.sendall(data)


def serve(client: socket.socket, ctx: ssl.SSLContext, to: tuple[str, int], notify: bool) -> None:
    client.settimeout(PATIENCE)
    with client:
        try:
            tls = ctx.wrap_socket(client, server_side=True)
        except OSError as e:             # (SSLError is one)
            say(f"failed: {getattr(e, 'reason', None) or e}")
            return
        with tls:
            name = getattr(tls, "front_name", None)
            say(f"{tls.version()} sni={name} resumed={tls.session_reused}")
            try:
                with socket.create_connection(to, timeout=PATIENCE) as web:
                    pump(tls, web)
                if notify:
                    tls.unwrap()
            except OSError:              # (the client closed first, or the web is not there)
                pass


def listen(at: tuple[str, int], ctx: ssl.SSLContext, to: tuple[str, int],
           notify: bool = True) -> tuple[str, int]:
    """Serves on threads of its own, until the process ends; where it listens."""
    server = socket.create_server(at)

    def accept():
        while True:
            client, _ = server.accept()
            threading.Thread(target=serve, args=(client, ctx, to, notify), daemon=True).start()
    threading.Thread(target=accept, daemon=True).start()
    return server.getsockname()


def main() -> None:
    parser = argparse.ArgumentParser(description="End TLS before a plain web, for the tests.")
    parser.add_argument("--listen", required=True, type=address, metavar="IP:PORT")
    parser.add_argument("--to", required=True, type=address, metavar="IP:PORT")
    parser.add_argument("--folder", required=True, metavar="DIR")
    parser.add_argument("--min", default="1.2", choices=VERSIONS)
    parser.add_argument("--max", default="1.3", choices=VERSIONS)
    parser.add_argument("--ciphers", default="ALL:@SECLEVEL=0", metavar="LIST")
    parser.add_argument("--key", default="rsa2048", choices=KEYS)
    parser.add_argument("--no-close-notify", action="store_true")
    args = parser.parse_args()
    ctx = context(args.folder, args.key, args.min, args.max, args.ciphers)
    ip, port = listen(args.listen, ctx, args.to, not args.no_close_notify)
    say(f"listening {ip}:{port}")
    sys.stdin.buffer.read()


if __name__ == "__main__":
    main()
