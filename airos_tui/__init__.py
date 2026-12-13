"""airos-tui: configure Ubiquiti airMAX antennas (airOS 8 and airOS 6) over HTTP/HTTPS.

It uses the same addresses as the device's own web interface, so it needs no SSH. See
docs/design.md for how each page mirrors the web, and the README for its use.
"""

# (set in core/version.py, so that device/ reads it from core and not from this root, which
# holds cli.py)
from .core.version import __version__

__all__ = ["__version__"]
