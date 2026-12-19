"""What the suites share: the program as a single namespace (T), the simulator (S), check(),
the simulated interface (FakeUI) and the paths.

At the start of each suite:

    from _common import FakeUI, check, fails, suite
    T, S, XDG = suite("network")    # its own XDG_DATA_HOME (the backups); all in Spanish
    tr = T.tr                       # what the program shows: tr("Invalid value"), in Spanish
"""
import ast
import contextlib
import glob
import importlib
import os
import pkgutil
import shutil
import signal
import sys
import time
import types

import _binary
from _paths import FIXTURES, HERE, ROOT, WORK  # noqa: F401  (the suites take them from here)

PACKAGE = os.path.join(ROOT, "airos_tui")
TUI = PACKAGE                                   # python3 TUI …: the program, as it is used
SIM = os.path.join(ROOT, "airos_simulator", "__main__.py")
# Which simulator the tests use (E01's C4): the Python one (AIROS_SIM unset or python), or with
# AIROS_SIM=rust the Rust binary, AIROS_SIM_BIN or the debug build of rust/ (_binary.py). SIM_CMD
# starts it as a process, as the scenarios do; suite() gives it to the suites as S.
if os.environ.get("AIROS_SIM") not in (None, "python", "rust"):
    sys.exit(f"AIROS_SIM={os.environ['AIROS_SIM']!r}: it is unset, python or rust")
RUST_SIM = os.environ.get("AIROS_SIM") == "rust"
if RUST_SIM:
    SIM_BIN = _binary.path()
    if not (os.path.isfile(SIM_BIN) and os.access(SIM_BIN, os.X_OK)):
        sys.exit(f"AIROS_SIM=rust: no simulator binary at {SIM_BIN}: build it (cargo build -p "
                 "airos-tui, in rust/) or point AIROS_SIM_BIN at it")
    SIM_CMD = [SIM_BIN]
else:
    SIM_CMD = [sys.executable, SIM]
SOURCES = sorted(glob.glob(os.path.join(PACKAGE, "**", "*.py"), recursive=True))
SIM_SOURCES = sorted(glob.glob(os.path.join(ROOT, "airos_simulator", "**", "*.py"),
                                recursive=True))

# The cases that only the Python simulator can serve, each with its reason and named as its suite.
# With AIROS_SIM=rust they are skipped (python_sim_only), and run.py fails if they are not, but for
# PYTHON_SIM_KEPT, test_discovery's: it is one device of four that the same checks look at, so it
# stays the Python one (python_sim) and nothing is skipped.
PYTHON_SIM_ONLY = {
    "test_app: HTTPS, with srv.socket wrapped in TLS": "the Rust simulator serves HTTP only",
    "test_discovery: an HTTPS simulator, with srv.socket wrapped in TLS":
        "the Rust simulator serves HTTP only",
    "test_limits: the device's effective_power replaced":
        "a Python method cannot be replaced in the binary",
    "test_pppoe: airOS 6's PPPoE page, by S.Handler":
        "it renders the Python handler's page in-process",
    "test_i18n: S.detect_language":
        "a Python function; core-i18n's cargo test covers the Rust one",
    "test_firmware: S.fw_update_arg":
        "a Python function; the binary's --fw-update errors are checked through S.main",
    "test_neighbors_netns: the simulator as a library, at 10.77.0.5":
        "the command line takes 127.0.0.0/8 only",
}
PYTHON_SIM_KEPT = "test_discovery: an HTTPS simulator, with srv.socket wrapped in TLS"

# The check that closes each group of e2e scenarios, whatever it ran: run.py does not count it as
# something checked.
E2E_CLOSING = "e2e: no screen left its dialog file behind"

fails = []


def check(name, cond, detail=""):
    print(("  OK   " if cond else "  FAIL ") + name + (f" [{detail}]" if detail and not cond
                                                       else ""))
    if not cond:
        fails.append(name)


def python_sim_only(case):
    """Whether to run a case of PYTHON_SIM_ONLY; with AIROS_SIM=rust it is skipped, saying so."""
    reason = PYTHON_SIM_ONLY[case]
    if RUST_SIM:
        print(f"  SKIP {case} [{reason}]")
    return not RUST_SIM


def python_sim(case):
    """The Python simulator, whatever AIROS_SIM says, for PYTHON_SIM_KEPT; with AIROS_SIM=rust it
    says so, and gives its make_server and main as they were before suite() took them away. Then
    any other case is an error."""
    reason = PYTHON_SIM_ONLY[case]
    module = importlib.import_module("airos_simulator")
    if not RUST_SIM:
        return module
    if case != PYTHON_SIM_KEPT:
        raise RuntimeError(f"AIROS_SIM=rust: only PYTHON_SIM_KEPT has the Python simulator: {case}")
    print(f"  PYTHON {case} [{reason}]")
    return types.SimpleNamespace(**{**vars(module), **_python_starts})


_python_starts = {}                             # the Python simulator's own make_server and main


def _refuse_python_sim():
    """With AIROS_SIM=rust, the Python simulator does not start in a suite's process: wherever its
    make_server and main are reached, calling them fails the suite, even one that catches the
    error. Its data and its Device stay, for sim_rust.py."""
    def refusal(name):
        def refused(*args, **kwargs):
            with contextlib.redirect_stdout(sys.__stdout__):     # (the suite may be taking it)
                check(f"with AIROS_SIM=rust, nothing calls the Python simulator's {name}", False)
            raise RuntimeError(f"AIROS_SIM=rust: the Python simulator's {name} was called, and "
                               "only PYTHON_SIM_KEPT may (python_sim)")
        return refused

    package = importlib.import_module("airos_simulator")
    for name in ("make_server", "main"):
        _python_starts.setdefault(name, getattr(package, name))
        for module in (package, package.server, package.cli):
            if hasattr(module, name):
                setattr(module, name, refusal(name))


def _modules(name="airos_tui"):
    """Every module of the package, its subpackages (core, device, screens) included."""
    pkg = importlib.import_module(name)
    return [pkg] + [importlib.import_module(info.name)
                    for info in pkgutil.walk_packages(pkg.__path__, prefix=name + ".")
                    if not info.name.endswith(".__main__")]


def _defined(path):
    """The names a module defines at its top level (assignments, functions, classes), but for
    __all__, which more than one has."""
    out = set()
    for node in ast.parse(open(path, encoding="utf-8").read()).body:
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            out.add(node.name)
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            for target in node.targets if isinstance(node, ast.Assign) else [node.target]:
                out |= {n.id for n in ast.walk(target) if isinstance(n, ast.Name)}
    return out - {"__all__"}


class Package:
    """airos_tui as one namespace, like the single file it used to be. Reading a name finds it
    in the module that defines it; assigning one (what the suites patch: discover, UI,
    PPPOE_POLL…) changes it in every module that uses it, so the program sees the change
    wherever it looks the name up."""

    def __init__(self, name="airos_tui"):
        mods = _modules(name)
        owner = {}
        for mod in mods:
            for n in _defined(mod.__file__):
                assert n not in owner, f"{n} is defined in {owner[n].__name__} and {mod.__name__}"
                owner[n] = mod
        object.__setattr__(self, "_modules", mods)
        object.__setattr__(self, "_owner", owner)

    def __getattr__(self, name):
        mod = self._owner.get(name)
        if mod is not None:
            return getattr(mod, name)
        for mod in self._modules:                # a module the program imports (socket…)
            if name in vars(mod):
                return vars(mod)[name]
        raise AttributeError(f"airos_tui has no {name!r}")

    def __setattr__(self, name, value):
        holders = [m for m in self._modules if name in vars(m)]
        if not holders:
            raise AttributeError(f"airos_tui has no {name!r}")
        for mod in holders:
            setattr(mod, name, value)

    def __dir__(self):
        return sorted(self._owner)


def suite(name, lang="es"):
    """Prepare a suite: its own XDG_DATA_HOME (where the program keeps its backups), the
    program and the simulator speaking lang. Returns (T, S, the XDG folder): S is the Python
    simulator or, with AIROS_SIM=rust, the Rust one in its place (sim_rust.py), and then the
    Python one refuses to start."""
    xdg = os.path.join(WORK, f"xdg-{name}")
    shutil.rmtree(xdg, ignore_errors=True)
    os.environ["XDG_DATA_HOME"] = xdg          # before importing: BACKUP_DIR depends on it
    os.environ["AIROS_TUI_STRICT"] = "1"       # (an unexpected error fails the suite)
    # (whether the screen is Linux's console: not from the tmux these tests may run in)
    os.environ.pop("TMUX", None)
    if ROOT not in sys.path:
        sys.path.insert(0, ROOT)
    T = Package()
    T.set_language(lang)
    os.environ["AIROS_LANG"] = lang            # main() picks the language again
    if RUST_SIM:
        _refuse_python_sim()
    S = importlib.import_module("sim_rust" if RUST_SIM else "airos_simulator")
    return T, S, xdg


def program():
    """How the suite that can check either program starts it (test_neighbors_netns): the Python one
    or, with AIROS_TUI_BIN, the Rust binary that it names, which it says. That one must be today's
    code: if it is not, the suite ends here."""
    name = _binary.PROGRAM
    if not os.environ.get(_binary.NAMED_BY[name]):
        return [sys.executable, TUI]
    binary = _binary.path(name)
    wrong = _binary.missing(name) or _binary.outdated(binary, name)
    if wrong:
        sys.exit(f"{_binary.NAMED_BY[name]}: {wrong}")
    print(f"the Rust program: {_binary.described(binary)}")
    return [binary]


def settle(srv):
    """Wait until the simulator has finished restarting its services."""
    while time.time() < srv.dev.down_until + 0.2:
        time.sleep(0.1)


def stop_process(proc):
    """Stop a simulator that the suite started as a process (SIM_CMD). One that had ended by itself
    fails the suite; of any other it says nothing."""
    ended = proc.poll() is not None
    proc.terminate()                           # (nothing, once it has ended)
    code = proc.wait(timeout=10)
    # (by this SIGTERM: -15, or 143 with run.py --coverage; any other code, it was ending already)
    if ended or code not in (-signal.SIGTERM, 128 + signal.SIGTERM):
        check("the simulator started as a process ended by itself", False, f"exit code {code}")


class FakeGauge:
    def __init__(self):
        self.texts = []        # what it showed, in order
        self.pcts = []         # and its percentages

    def update(self, pct, text):
        self.texts.append(text)
        self.pcts.append(pct)

    def close(self):
        pass


class FakeUI:
    """Answers from a script [(kind, value)]; the value can be a function."""

    def __init__(self, script=()):
        self.script = list(script)
        self.log = []
        self.menus = []        # (title, items, default) of each menu shown
        self.watched = []      # the texts of each live screen (watch)
        self.inputs = []       # the initial value of each text field (inputbox)
        self.infos = []        # (title, text) of each wait notice (infobox)
        self.gauges = []       # each progress bar (its texts, in .texts)

    def _next(self, kind, title, text):
        self.log.append((kind, title, text))
        assert self.script, f"no answer for {kind} {title!r}"
        k, v = self.script.pop(0)
        assert k == kind, f"expected {k}, got {kind} {title!r}"
        return v() if callable(v) else v

    def msgbox(self, title, text):
        self.log.append(("msgbox", title, text))

    def infobox(self, title, text):
        self.infos.append((title, text))

    def yesno(self, title, text, yes="Yes", no="No", default_no=False, timeout=None):
        return self._next("yesno", title, text)

    def ask(self, title, text, **kw):
        return self.yesno(title, text, **kw) == 0

    def inputbox(self, title, text, init=""):
        self.inputs.append(init)
        return self._next("input", title, text)

    def menu(self, title, text, items, default=None, ok="", cancel=""):
        self.menus.append((title, list(items), default))
        return self._next("menu", title, text)

    def passwordbox(self, title, text):
        return self._next("password", title, text)

    def textbox(self, title, text):
        self.log.append(("textbox", title, text))

    def gauge(self, title, text):
        g = FakeGauge()
        self.gauges.append(g)
        return g

    def watch(self, title, render, interval=1.0, until=None):
        """A live screen: the script says how many times it is drawn before the key (or until
        until() says it is over)."""
        times = self._next("watch", title, "")
        shown = []
        for _ in range(times):
            shown.append(render())
            if until is not None and until():
                break
        self.watched.append(shown)

    def titles(self, kind="msgbox"):
        return [t for k, t, _ in self.log if k == kind]

    def clear(self):
        pass
