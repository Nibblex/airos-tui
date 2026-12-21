"""Tests of the package's layers: core/ → device/ → screens/ → the root (cli.py), each module
importing only its own layer or earlier ones (AGENTS.md), the names that the modules of the Rust
port's contracts list in __all__, and no other module with one, the version, set in
core/version.py and re-exported by the root as publish.yml reads it, and the recordings of the
port's units, made from today's files."""
import ast
import glob
import hashlib
import importlib
import json
import os
import re
import subprocess
import sys

from _common import _defined, check, fails, PACKAGE, ROOT, SOURCES, suite  # noqa: E402
T, S, XDG = suite("layers")

LAYERS = {"core": 0, "device": 1, "screens": 2}
ROOT_LAYER = 3                                  # airos_tui/__init__.py, cli.py, __main__.py
LAYER_NAMES = ["core", "device", "screens", "the root"]


def module_of(path):
    """airos_tui.device.client for airos_tui/device/client.py (the package for __init__.py)."""
    parts = os.path.relpath(path, os.path.dirname(PACKAGE))[:-len(".py")].split(os.sep)
    return ".".join(parts[:-1] if parts[-1] == "__init__" else parts)


MODULES = {module_of(p) for p in SOURCES}


def layer(module):
    """The layer of a module of airos_tui (or of a package of it)."""
    parts = module.split(".")
    return LAYERS.get(parts[1], ROOT_LAYER) if len(parts) > 1 else ROOT_LAYER


def imported(path, source=None):
    """[(line, module of airos_tui)] that the file imports, wherever the import is (inside
    functions too), the relative ones resolved; `from X import name` counts as X.name when
    that is a module."""
    me = module_of(path)
    package = me if os.path.basename(path) == "__init__.py" else me.rpartition(".")[0]
    tree = ast.parse(source if source is not None else open(path, encoding="utf-8").read())
    out = []
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            out += [(node.lineno, a.name) for a in node.names
                    if a.name.split(".")[0] == "airos_tui"]
        elif isinstance(node, ast.ImportFrom):
            if node.level:
                base = package.split(".")[:len(package.split(".")) - (node.level - 1)]
                target = ".".join(base + ([node.module] if node.module else []))
            else:
                target = node.module or ""
            if target.split(".")[0] != "airos_tui":
                continue
            for a in node.names:
                sub = f"{target}.{a.name}"
                out.append((node.lineno, sub if sub in MODULES else target))
    return out


def breaches(path, source=None):
    """The imports of a later layer: [(line, module)]."""
    mine = layer(module_of(path))
    return [(line, mod) for line, mod in imported(path, source) if layer(mod) > mine]


print("=== the layers: each module imports only its layer or earlier ones ===")
for name, level in [*LAYERS.items(), ("the root", ROOT_LAYER)]:
    files = [p for p in SOURCES if layer(module_of(p)) == level]
    bad = [f"{os.path.relpath(p, ROOT)}:{line} imports {mod} ({LAYER_NAMES[layer(mod)]})"
           for p in files for line, mod in breaches(p)]
    check(f"{name}: {len(files)} modules, none imports a later layer", files and not bad,
          "; ".join(bad))

# (the check itself: it sees the forms that would bring the false cycle back, AD-7)
client = os.path.join(PACKAGE, "device", "client.py")
for what, code in [("from .. import __version__", "from .. import __version__"),
                   ("from ..cli import", "from ..cli import main"),
                   ("import airos_tui", "import airos_tui"),
                   ("from airos_tui import", "from airos_tui import __version__"),
                   ("from ..screens import a module", "from ..screens import app"),
                   ("an import inside a function",
                    "def f():\n    from ..screens.app import App\n")]:
    check(f"it sees a breach in device/: {what}", breaches(client, code))
check("and lets device/ import core/ and device/",
      not breaches(client, "from ..core.version import __version__\nfrom .limits import x\n"
                           "from . import discovery\n"))
cli = os.path.join(PACKAGE, "cli.py")
check("cli.py imports core/, device/ and screens/ (what it sees is not empty)",
      {layer(mod) for _, mod in imported(cli)} == {0, 1, 2})

print("=== __all__: the public names, and the _names of the Rust port's contracts (C15) ===")
# rust-anything's `bridge` leaves out a _name that __all__ does not have, and says nothing. The
# contract is read, not copied here, so that it cannot change without its module; and so is every
# later epic's, which may add _names to a module of an earlier one.
PORTED = {}
for contract in glob.glob(os.path.join(ROOT, "_bmad-output", "initiative-rust-port", "tickets",
                                       "epic-*", "arch-epic-*", "contract.yaml")):
    for module, names in re.findall(r"^ +((?:core|device)/\w+\.py): \[([^]]*)\]",
                                    open(contract, encoding="utf-8").read(), re.M):
        PORTED.setdefault(os.path.join(PACKAGE, *module.split("/")), set()).update(
            re.findall(r"\w+", names))
# (core-i18n's module has no __all__: AD-37)
UNITS = {os.path.join(PACKAGE, *unit.split("-", 1)) + ".py"
         for unit in os.listdir(os.path.join(ROOT, "rust", "units"))
         if unit.startswith(("core-", "device-")) and unit != "core-i18n"}


def misnamed(path, given):
    """What is wrong in the module's __all__, given the _names that the contract has for it."""
    wanted = {name for name in _defined(path) if not name.startswith("_")} | given
    body = ast.parse(open(path, encoding="utf-8").read()).body
    listed = [ast.literal_eval(node.value) for node in body if isinstance(node, ast.Assign)
              and [t.id for t in node.targets if isinstance(t, ast.Name)] == ["__all__"]]
    if len(listed) != 1:
        return [f"{len(listed)} __all__"]
    names = listed[0]
    twice = {name for name in names if names.count(name) > 1}
    return ([f"{name} is not in it" for name in sorted(wanted - set(names))]
            + [f"{name} is neither public nor in the contract" for name in names
               if name not in wanted]
            + [f"{name} is there twice" for name in sorted(twice)]
            + [f"{name} is not in the module" for name in sorted(given - _defined(path))])


def unlisted(paths):
    """Those of paths whose module sets an __all__ that no contract lists: its _names would be
    nobody's to keep (C15)."""
    def sets_all(path):
        for node in ast.parse(open(path, encoding="utf-8").read()).body:
            if isinstance(node, ast.Assign):
                targets = node.targets
            elif isinstance(node, (ast.AnnAssign, ast.AugAssign)):
                targets = [node.target]
            else:
                continue
            if any(isinstance(t, ast.Name) and t.id == "__all__" for t in targets):
                return True
        return False
    return [path for path in paths if path not in PORTED and sets_all(path)]


check(f"the contracts have the module of each of the {len(UNITS)} units, and their _names",
      UNITS and set(PORTED) >= UNITS and any(PORTED.values()), str(PORTED))
for path, given in PORTED.items():
    problems = misnamed(path, given)
    check(f"{os.path.relpath(path, PACKAGE)}: its public names and its {len(given)} of the "
          "contract", not problems, "; ".join(problems))
bare = unlisted(SOURCES)
check(f"no module but those {len(PORTED)} has an __all__", not bare,
      ", ".join(os.path.relpath(path, PACKAGE) for path in bare))

# (the check itself, on a copy of a module)
config = os.path.join(PACKAGE, "core", "config.py")
text, copy = open(config, encoding="utf-8").read(), os.path.join(XDG, "config.py")
os.makedirs(XDG, exist_ok=True)
for what, old, new, said in [
        ("a public name that it lacks", '"js_round", ', "", "js_round is not in it"),
        ("a name of the contract that it lacks", '"_find", ', "", "_find is not in it"),
        ("a _name that the contract lacks", '"_find", ', '"_find", "_other", ',
         "_other is neither public nor in the contract"),
        ("a name of the contract that the module lacks", "def _find(", "def _found(",
         "_find is not in the module"),
        ("no __all__", "__all__ = [", "names = [", "0 __all__")]:
    with open(copy, "w", encoding="utf-8") as f:
        f.write(text.replace(old, new))
    problems = misnamed(copy, PORTED.get(config, set()))
    check(f"it sees {what}", text.count(old) == 1 and problems == [said], "; ".join(problems))
# (the copy is no contract's: it is named with an __all__, and not without one)
bare = {}
for what, written in [("with", text), ("without", text.replace("__all__ = [", "names = ["))]:
    with open(copy, "w", encoding="utf-8") as f:
        f.write(written)
    bare[what] = unlisted([config, copy])
check("it names a module with an __all__ that no contract lists, and only that one",
      bare == {"with": [copy], "without": []}, str(bare))

print("=== the version: set in core/version.py, re-exported by the root ===")
version = importlib.import_module("airos_tui.core.version")
check("airos_tui.__version__ is core/version.py's",
      getattr(importlib.import_module("airos_tui"), "__version__", None) == version.__version__)
# (publish.yml's check, as it runs: a fresh interpreter, from the repository)
out = subprocess.run([sys.executable, "-c", "import airos_tui; print(airos_tui.__version__)"],
                     cwd=ROOT, capture_output=True, text=True, timeout=60)
check("and publish.yml's command prints it", out.returncode == 0
      and out.stdout.strip() == version.__version__, out.stderr.strip()[-200:])

print("=== the units' recordings: made from today's files ===")
# rust-anything's `diff`, which CI's `rust` job runs on each unit, refuses a recording older than a
# change in its module or in what that imports, the version too. Record such a unit and gate it
# again, and then those that depend on it (rust/RULES.md, "Gated again").


def changed(recorded):
    """The files that are not as they were when a unit was recorded (its recorded-from.json)."""
    out = []
    for name, sha256 in recorded["file_sha256"].items():
        path = os.path.join(ROOT, name)
        if not os.path.exists(path):
            out.append(f"{name} is gone")
        elif hashlib.sha256(open(path, "rb").read()).hexdigest() != sha256:
            out.append(f"{name} has changed")
    return out


units = sorted(glob.glob(os.path.join(glob.escape(ROOT), "rust", "units", "*", "Cargo.toml")))
check("there are units", len(units) >= 11, str(len(units)))
for unit in map(os.path.dirname, units):
    recorded = json.load(open(os.path.join(unit, "recorded-from.json"), encoding="utf-8"))
    files = recorded["file_sha256"]
    check(f"{os.path.basename(unit)}, recorded from {len(files)} files: none has changed",
          files and not changed(recorded), "; ".join(changed(recorded)))
check("it sees one that has changed, and one that is gone",
      changed({"file_sha256": {"airos_tui/core/version.py": "0" * 64, "airos_tui/none.py": ""}})
      == ["airos_tui/core/version.py has changed", "airos_tui/none.py is gone"])

print("FAILURES:", fails if fails else "none")
sys.exit(1 if fails else 0)
