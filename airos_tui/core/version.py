"""The program's version: the one place it is set. The build (pyproject.toml) reads it from
here; the package's root re-exports it as airos_tui.__version__, which publish.yml checks
against the release's tag; --version shows it, and the User-Agents of the device's client and
of the firmware check carry it."""

__version__ = "2.1.2"
