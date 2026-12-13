"""The program's version: the one place it is set. The package's root re-exports it, the build
(pyproject.toml) reads it from here, and the User-Agents of the device's client and of the
firmware check carry it."""

__version__ = "2.1.1"
