"""The Rust simulator in the place of the Python one (E01's C4): what _common.py gives the suites
as S with AIROS_SIM=rust.

make_server() starts the binary (AIROS_SIM_BIN) as a process of its own, and the object it
returns stands for the Python's server: srv.dev reads and changes the device through the control
API (C3: GET and POST under /__sim/, which the binary answers with --control). Each read is a
request, so a suite sees what the Rust simulator has and never a copy of it.

What needs no server (BOARD, MAC, cfg_text, the frames, a Device as test data) is the Python
simulator's own. Any other name of it is refused, and so are the device's attributes that C3 does
not name: nothing here falls back to the Python simulator unseen (PYTHON_SIM_ONLY, in _common.py,
names the cases that need it). What would change a copy and not the simulator is an error too: to
write inside a session, at that line; to change a table of the Python one other than BOARD (which
goes to the binary), at the next start.

The simulators of a suite share their passwords' hashes in a file (--sim-passwords), as the Python
ones share SIM_PASSWORDS. The file holds passwords: it is in the run's work folder, with mode
0600, and goes when the suite ends, as does every simulator still running. One whose suite is
killed ends too: its standard input, a pipe from here, closes. The other way round, a simulator
that ends by itself once started fails its suite, whatever the suite does with the error.
"""
import atexit
import contextlib
import copy
import json
import os
import socket
import subprocess
import sys
import tempfile
import threading
import time
import types
from collections.abc import Mapping, MutableMapping, Sequence

import airos_simulator as _python
import airos_simulator.data as _python_data
from _common import SIM_CMD, WORK              # (complete by now: its suite() imports this one)
from airos_simulator.cfgfile import SIM_PASSWORDS

# (as they are now: some suites replace them for a while, with a simulator running)
_Popen, _socket = subprocess.Popen, socket.socket
_time, _sleep = time.time, time.sleep

START = 60                     # seconds a simulator has to answer once started,
ANSWER = 60                    # to answer a request,
STOP = 20                      # to end once asked to,
MAIN = 60                      # and main(), to end by itself;
GONE = 5                       # and for its end to be seen, once its connections are closed

# What comes from the Python simulator: data, and functions that need no server
_DATA = frozenset((
    "BOARD", "COMMON_CFG", "COUNTRIES", "FIRMWARE", "LEASES", "MAC", "MODEL", "NEIGHBORS",
    "NET_BRIDGE", "NET_ROUTER", "PPPOE_PASSWORD", "PPPOE_SESSION", "PPPOE_USER", "SURVEY_APS",
    "Device", "_checksum", "airview_payload", "cdp_frame", "cfg_text", "lldp_frame", "parse_cfg",
    "regdomain_v6", "regdomain_v8", "sim_hash"))
# (the tables as the binary has them: BOARD, whose changes it takes, and the others)
_BOARD = copy.deepcopy(_python.BOARD)
_TABLES = copy.deepcopy({name: value for name, value in vars(_python_data).items()
                         if name != "BOARD" and not name.startswith("__")
                         and isinstance(value, (int, float, str, list, tuple, dict))})


class SimError(RuntimeError):
    """The Rust simulator did not start, ended, or refused a control request. Not an OSError nor
    an AirOSError: no suite expects it."""


def __getattr__(name):
    if name in _DATA:
        return getattr(_python, name)
    raise AttributeError(f"the Rust simulator has no {name!r}: it only makes sense inside the "
                         "Python one's process (a case for PYTHON_SIM_ONLY, in _common.py)")


def _check_tables():
    """Nothing that a suite has changed would stay here, unseen by the binary: a table of the Python
    simulator, or one of its names given another value in this module."""
    changed = {name for name, was in _TABLES.items() if getattr(_python_data, name, None) != was}
    changed |= {name for name in _DATA & globals().keys()
                if globals()[name] != getattr(_python, name)}
    if changed:
        raise SimError(f"changed by the suite, and the Rust simulator would not see it: "
                       f"{', '.join(sorted(changed))} (only the keys of BOARD reach it)")


# -- the processes and their passwords -----------------------------------------------------

_servers = []                                  # every one started, until the suite ends
_shared = {"path": None, "written": set()}     # the passwords' file, and the hashes put in it
_shared_lock = threading.Lock()
_PID = os.getpid()


def _share_passwords():
    """Put what the Python's registry has (the hashes of a Device used as data) in the file the
    simulators share; returns its path."""
    with _shared_lock:
        if _shared["path"] is None:
            fd, _shared["path"] = tempfile.mkstemp(prefix="sim-passwords-", dir=WORK)
            os.close(fd)
        new = {h: p for h, p in list(SIM_PASSWORDS.items())
               if h not in _shared["written"] and "\n" not in p}
        if new:
            with open(_shared["path"], "ab", buffering=0) as f:
                f.write("".join(f"{h}\t{p}\n" for h, p in new.items()).encode())
            _shared["written"].update(new)
        return _shared["path"]


@atexit.register
def _end():
    """End the simulators still running, and delete the file of the passwords. The suite fails if
    one of them, stopped or not, had ended by itself."""
    if os.getpid() != _PID:                    # (a fork of the suite: they are not its own)
        return
    for srv in _servers:
        try:
            srv.shutdown()
        except Exception as e:
            print(f"sim_rust: {e}", file=sys.stderr)
    if _shared["path"] is not None:
        with contextlib.suppress(FileNotFoundError):
            os.unlink(_shared["path"])
    dead = [srv for srv in _servers if srv.ended is not None]
    for srv in dead:
        print("  FAIL the Rust simulator at {}:{} ended by itself".format(*srv.server_address),
              f"[exit code {srv.ended}]")
    if dead:                                   # (the exit code is already decided: only so)
        sys.stdout.flush()
        sys.stderr.flush()
        os._exit(1)


def main(argv=None):
    """The binary's command line, as the Python's main(argv): what it writes goes to sys.stdout
    and sys.stderr, and it ends with its exit code. A command line that starts a simulator is
    stopped when its time runs out."""
    proc = _Popen([*SIM_CMD, *(sys.argv[1:] if argv is None else argv)],
                  stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        out, err = proc.communicate(timeout=MAIN)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.communicate()
        raise SimError(f"main({argv}) did not end in {MAIN} s") from None
    sys.stdout.write(out.decode())
    sys.stderr.write(err.decode())
    raise SystemExit(proc.returncode)


# -- the server ----------------------------------------------------------------------------

def make_server(version, port, user="ubnt", password="ubnt", restart=8.0, test_secs=180,
                bind="127.0.0.1", verbose=False, mode="bridge", mgmt_ip=None,
                dhcp_ip="127.0.0.77", discovery_port=None, station=False, announce=None,
                announce_every=60.0, emergency=-1, fw_update=None, web_follow=False,
                flash_delay=0.0, setup_wizard=True, first_setup=False, factory_password=False):
    """A Rust simulator with the Python's arguments, already answering."""
    _check_tables()
    values = {"airos": version, "port": port, "user": user, "password": password,
              "restart": restart, "test-time": test_secs, "bind": bind, "mode": mode,
              "mgmt-ip": mgmt_ip, "dhcp-ip": dhcp_ip, "discovery": discovery_port,
              "announce": announce, "announce-every": announce_every,
              "emergency": None if emergency == -1 else emergency, "fw-update": fw_update}
    flags = {"verbose": verbose, "station": station, "web-follow": web_follow,
             "no-setup-wizard": not setup_wizard, "first-setup": first_setup,
             "factory-password": factory_password}
    args = [f"--{name}={value}" for name, value in values.items() if value is not None]
    args += [f"--{name}" for name, on in flags.items() if on]
    srv = _Server((mgmt_ip or bind, port), args, bool(mgmt_ip or web_follow))
    try:
        if flash_delay:                        # (which has no flag)
            srv.dev.flash_delay = flash_delay
        was, now = _BOARD[version], _python.BOARD[version]
        if was.keys() - now.keys():
            raise SimError("a key of BOARD cannot be taken away from the Rust simulator")
        changed = {k: v for k, v in now.items() if was.get(k) != v}
        if changed:
            srv.dev.board = changed
    except BaseException:
        srv.shutdown()
        raise
    return srv


def serve_discovery(dev, bind, port):
    """The device also answers Ubiquiti discovery at bind:port."""
    if not isinstance(dev, _Device):
        raise TypeError("serve_discovery: a device of the Rust simulator is needed")
    dev._srv.call("serve_discovery", bind, port)


class _Server:
    """What the suites use of the Python's server. It serves from the start, in its process."""
    __slots__ = ("_last", "_lock", "_over", "_proc", "cluster", "dev", "ended", "server_address")

    def __init__(self, address, args, cluster):
        self.server_address = address
        self._over, self._last = False, None   # (whether it has ended, and its state then)
        self.ended = None                      # its exit code, if it ended by itself once started
        self._lock = threading.RLock()
        started = _time()
        self._proc = _Popen([*SIM_CMD, *args, "--control",
                             f"--sim-passwords={_share_passwords()}"],
                            stdin=subprocess.PIPE, stdout=subprocess.DEVNULL)
        _servers.append(self)
        self._wait(started)
        self.dev = _Device(self)
        if cluster:
            self.cluster = types.SimpleNamespace(shutdown=self.shutdown)

    def _wait(self, started):
        """Until it answers. With its port taken, what answers there may be another simulator, for
        as long as this one takes to find out and end: only one that booted since is this one."""
        while _time() < started + START:
            if self._proc.poll() is not None:
                break
            try:
                if self._ask("GET", "state")["boot"] >= started:
                    return
            except (OSError, ValueError, KeyError, SimError):
                pass                           # (nobody there yet, or not a simulator)
            _sleep(0.01)
        ended = self._proc.poll()
        self._over = True
        self._kill()
        raise SimError("the Rust simulator at {}:{} ".format(*self.server_address) + (
            f"did not answer in {START} s" if ended is None else f"ended with code {ended}"))

    # -- the control API --

    def _ask(self, method, path, body=None):
        """A request to its first listener (which it never closes), and the JSON of its answer."""
        data = b"" if body is None else json.dumps(body, default=_plain).encode()
        raw = b""
        with _socket(socket.AF_INET, socket.SOCK_STREAM) as s:
            s.settimeout(ANSWER)
            s.connect(self.server_address)
            s.sendall(f"{method} /__sim/{path} HTTP/1.0\r\nContent-Length: {len(data)}\r\n\r\n"
                      .encode() + data)
            while chunk := s.recv(1 << 18):
                raw += chunk
        head, _, answer = raw.partition(b"\r\n\r\n")
        status = head.split(b" ", 2)[1:2]
        answer = json.loads(answer)
        if not isinstance(answer, dict):
            raise ValueError("not a simulator's answer")
        if status != [b"200"]:
            raise SimError(f"{method} /__sim/{path}: {answer.get('error', answer)}")
        return answer

    def _control(self, *request):
        """_ask, sharing first the passwords the Python's registry has."""
        if self._over:
            raise SimError(f"{request[1]}: this simulator has ended")
        _share_passwords()
        try:
            if self._proc.poll() is not None:  # (what answers there now would be another one)
                raise ConnectionError("its process has ended")
            return self._ask(*request)
        except (OSError, ValueError) as e:
            self._look()
            raise SimError(f"{request[1]}: the Rust simulator does not answer ({e!r}; its exit "
                           f"code: {self._proc.poll()})") from e

    def _look(self):
        """A request failed: if its process has ended, and shutdown() has not had its answer to
        stop, it ended by itself."""
        with self._lock:                       # (another thread's shutdown(), if any, is over)
            if not self._over:
                with contextlib.suppress(subprocess.TimeoutExpired):
                    self.ended = self._proc.wait(timeout=GONE)

    def state(self):
        """Every field of the device now or, once it has ended, as it was then."""
        return self._last or self._control("GET", "state")

    def read(self, name):
        try:
            return self.state()[name]
        except KeyError:
            raise AttributeError(f"the Rust simulator's device has no {name!r} (C3 does not "
                                 "name it)") from None

    def change(self, **parts):
        self._control("POST", "state", parts)

    def call(self, name, *args):
        result = self._control("POST", "call", {"name": name, "args": args})["result"]
        if isinstance(result, dict) and result.keys() == {"$hex"}:
            return bytes.fromhex(result["$hex"])
        return result

    # -- as the Python's --

    def serve_forever(self):
        """Nothing to do: it already serves."""

    def shutdown(self):
        """Keep its state, end the process and wait for it. Nothing, once ended; an error if it
        ended by itself."""
        with self._lock:
            if self._over:
                return
            try:
                self._last = self._control("GET", "state")
                self._control("POST", "stop")
                self._proc.wait(timeout=STOP)
            except subprocess.TimeoutExpired:
                raise SimError(f"the Rust simulator did not end in {STOP} s") from None
            finally:
                self._over = True
                self._kill()

    server_close = shutdown

    def _kill(self):
        """Its process, gone, however it was."""
        self._proc.stdin.close()
        if self._proc.poll() is None:
            self._proc.kill()
        self._proc.wait()


# -- the device ----------------------------------------------------------------------------

def _plain(value):
    """For json: what a device gives read only, when it is written to another."""
    if isinstance(value, Mapping):
        return dict(value.items())
    raise TypeError(f"{type(value).__name__} cannot be sent to the Rust simulator")


_CALLS = frozenset((
    "tick", "airview_data", "firewall_listing", "portfw_listing", "reachable_ips",
    "discovery_reply", "status", "effective_power", "endpoints", "leases", "set_password",
    "backup_file"))


class _Device:
    """srv.dev: each field read or written, and each method called, is a request. The dicts that
    are not one of its configurations or its sessions come read only: they are copies, and writing
    in one would change nothing."""

    def __init__(self, srv):
        object.__setattr__(self, "_srv", srv)
        object.__setattr__(self, "_fields", frozenset(srv.state()))
        # (each change goes through at once, under the device's own lock)
        object.__setattr__(self, "lock", contextlib.nullcontext())

    def __getattr__(self, name):
        srv = self._srv
        if name in _CALLS:
            def method(*args):
                result = srv.call(name, *args)
                return [tuple(at) for at in result] if name == "endpoints" else result
            return method
        value = srv.read(name)
        if name in ("running", "saved", "system"):
            return _Config(srv, name)
        if name == "sessions":
            return _Sessions(srv)
        if name == "events":
            return _Events(srv)
        if name in ("at", "setup_before_backup") and value is not None:
            return tuple(value)
        return types.MappingProxyType(value) if isinstance(value, dict) else value

    def __setattr__(self, name, value):
        if name not in self._fields:
            raise AttributeError(f"the Rust simulator's device has no {name!r} to write (C3 does "
                                 "not name it)")
        if isinstance(value, Mapping):
            value = dict(value.items())
        self._srv.change(set={name: list(value) if isinstance(value, _Events) else value})


class _Field:
    """A field that is read again each time it is used."""

    def __init__(self, srv, name):
        self._srv, self._name = srv, name

    def _read(self):
        return self._srv.read(self._name)

    def __len__(self):
        return len(self._read())

    def __iter__(self):
        return iter(self._read())

    def __getitem__(self, key):
        return self._read()[key]

    def __repr__(self):
        return repr(self._read())


class _Dict(_Field, Mapping):
    """A dict, with the views of one read (Mapping's own would read again for each key). To copy
    one, dict(cfg.items()): dict(cfg) and {**cfg} make a request per key, and what changes
    meanwhile may mix two states."""

    def keys(self):
        return self._read().keys()

    def values(self):
        return self._read().values()

    def items(self):
        return self._read().items()


class _Config(_Dict, MutableMapping):
    """One of the device's three configurations: each change, one request with its keys."""

    def _edit(self, keys):
        self._srv.change(cfg={self._name: keys})

    def __setitem__(self, key, value):
        self.update({key: value})

    def __delitem__(self, key):
        self._read()[key]                      # (its KeyError)
        self._edit({key: None})

    def update(self, other=(), **kwargs):
        new = dict(other.items() if isinstance(other, Mapping) else other, **kwargs)
        if None in new.values():               # (which would delete its key)
            raise TypeError(f"{self._name}: None is not a value")
        self._edit(new)

    def pop(self, key, *default):
        value = self._read().get(key)
        if value is None:
            return {}.pop(key, *default)       # (the default, or its KeyError)
        self._edit({key: None})
        return value

    def clear(self):
        self._srv.change(replace={self._name: {}})


class _Sessions(_Dict):
    """Its sessions, each one read only."""

    def __init__(self, srv):
        super().__init__(srv, "sessions")

    def _read(self):
        return {sid: types.MappingProxyType(session) for sid, session in super()._read().items()}

    def __delitem__(self, sid):
        self._read()[sid]                      # (its KeyError)
        self._srv.change(sessions={"delete": [sid]})

    def clear(self):
        self._srv.change(sessions={"clear": True})


class _Events(_Field, Sequence):
    def __init__(self, srv):
        super().__init__(srv, "events")

    def __contains__(self, event):
        return event in self._read()

    def __eq__(self, other):
        return self._read() == (other._read() if isinstance(other, _Events) else other)

    __hash__ = None

    def count(self, event):
        return self._read().count(event)

    def index(self, *args):
        return self._read().index(*args)

    def append(self, event):
        self._srv.change(events={"append": [event]})

    def clear(self):
        self._srv.change(events={"clear": True})
