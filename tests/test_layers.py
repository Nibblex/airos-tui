"""Tests of the package's layers: core/ → device/ → screens/ → the root (cli.py), each module
importing only its own layer or earlier ones (AGENTS.md), and the version, set in
core/version.py and re-exported by the root as publish.yml reads it."""
import ast
import importlib
import os
import subprocess
import sys

from _common import check, fails, PACKAGE, ROOT, SOURCES, suite  # noqa: E402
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

print("=== the version: set in core/version.py, re-exported by the root ===")
version = importlib.import_module("airos_tui.core.version")
check("airos_tui.__version__ is core/version.py's",
      getattr(importlib.import_module("airos_tui"), "__version__", None) == version.__version__)
# (publish.yml's check, as it runs: a fresh interpreter, from the repository)
out = subprocess.run([sys.executable, "-c", "import airos_tui; print(airos_tui.__version__)"],
                     cwd=ROOT, capture_output=True, text=True, timeout=60)
check("and publish.yml's command prints it", out.returncode == 0
      and out.stdout.strip() == version.__version__, out.stderr.strip()[-200:])

print("FAILURES:", fails if fails else "none")
sys.exit(1 if fails else 0)
