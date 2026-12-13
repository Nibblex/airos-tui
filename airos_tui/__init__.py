"""airos-tui: configure Ubiquiti airMAX antennas (airOS 8 and airOS 6) over HTTP/HTTPS.

It uses the same addresses as the device's own web interface, so it needs no SSH. See
docs/design.md for how each page mirrors the web, and the README for its use.
"""

# The version is set in core/version.py, so that device/ reads it from core and not from this
# root, which holds cli.py (tests/test_layers.py checks it). It stays re-exported here, as
# airos_tui.__version__: the package's public name, which publish.yml reads. A merge of main
# that bumps the version on this line: keep this import, and put main's number in
# core/version.py.
from .core.version import __version__ as __version__
