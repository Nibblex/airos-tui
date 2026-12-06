"""The radio on or off: its wireless interface (WLAN0, ath0), as each web turns it off.

Neither web has a switch for the radio itself: both refuse a configuration with radio.status
or radio.1.status disabled (a backup with them is "Invalid configuration file structure").
Both turn its interface off instead, with netconf.N.up of ath0; then their main page shows
the wireless as disabled.

  airOS 8: Network → Interfaces → WLAN0 → Enabled, a section only its advanced
           configuration mode shows. Its Interface model writes netconf.N.up and, if ath0
           has no netconf entry (its router templates, as this program saves them), makes
           one: status, devname, up, MTU and its automatic IP off. It does not let WLAN0 be
           disabled while the management is on it (the mlan role, bridge mode).
  airOS 6: Network → "Disable Network": none, one interface, LAN0 and LAN1, or in SOHO mode
           LAN1 and WLAN0. On saving, every netconf entry gets its up (disabled for the chosen
           ones); one enabled again in bridge mode gets its port of the first bridge back,
           if that bridge can have it.

Changing the network mode, or going back to the simple mode by building the network again,
turns it on: its mode's template has it on.
"""
from __future__ import annotations

from ..core.i18n import tr
from ..core.config import Config, _find, _indices, _next_index, _on
from .network import main_iface, net_mode
from .netmode import DEFAULT_MTU
from .advnet import cfg_mode_advanced

RADIO_DEVNAME = "ath0"


def _ui_name(devname: str) -> str:
    """eth0 → LAN0, ath0 → WLAN0, as both webs name them."""
    return devname.replace("eth", "LAN").replace("ath", "WLAN")


def radio_on(cfg: Config, flavor: str | None = None) -> bool:
    """Whether its wireless interface is up, as each web reads it: airOS 8, unless a netconf
    entry of ath0 has up disabled; airOS 6, unless an enabled one has."""
    for n in _indices(cfg, "netconf"):
        if (cfg.get(f"netconf.{n}.devname") == RADIO_DEVNAME
                and cfg.get(f"netconf.{n}.up") == "disabled"
                and (flavor != "v6" or _on(cfg, f"netconf.{n}.status"))):
            return False
    return True


# -- airOS 6: "Disable Network" --

def _v6_disabled(cfg: Config) -> set[str]:
    """What its select shows as disabled: the enabled netconf entries with up disabled."""
    return {cfg.get(f"netconf.{n}.devname") or "" for n in _indices(cfg, "netconf")
            if _on(cfg, f"netconf.{n}.status") and cfg.get(f"netconf.{n}.up") == "disabled"}


def _v6_offered(cfg: Config, board: dict) -> list[frozenset[str]]:
    """Its select's options: none, each interface of the board (its Ethernet ports and
    ath0), and LAN0/LAN1 together (if it has eth1) or, in SOHO mode, LAN1/WLAN0."""
    ports = [f"eth{i}" for i in range(int(board.get("board.phycount") or 1))] + ["ath0"]
    out = [frozenset()] + [frozenset([p]) for p in ports]
    if net_mode(cfg) == "soho":
        out.append(frozenset(["eth1", "ath0"]))
    elif "eth1" in ports:
        out.append(frozenset(["eth0", "eth1"]))
    return out


def _v6_plan(cfg: Config, chosen: set[str]) -> dict[str, str]:
    """What its page writes on saving with that choice."""
    up: dict[str, str] = {}
    bridges = _indices(cfg, "bridge")
    b = bridges[0] if bridges else None
    for n in _indices(cfg, "netconf"):
        dev = cfg.get(f"netconf.{n}.devname") or ""
        on = dev not in chosen
        if on and b is not None and net_mode(cfg) == "bridge" \
                and cfg.get(f"netconf.{n}.up") == "disabled":
            ports = _indices(cfg, f"bridge.{b}.port")
            port = next((p for p in ports
                         if cfg.get(f"bridge.{b}.port.{p}.devname") == dev), None)
            taken = any((cfg.get(f"bridge.{b}.port.{p}.status") or "enabled") == "enabled"
                        and (cfg.get(f"bridge.{b}.port.{p}.devname") or "").startswith(dev)
                        for p in ports)
            if port is not None and not taken:      # (its canHavePort)
                up[f"bridge.{b}.port.{port}.status"] = "enabled"
        up[f"netconf.{n}.up"] = "enabled" if on else "disabled"
    return {k: v for k, v in up.items() if cfg.get(k) != v}


# -- both --

def radio_problem(cfg: Config, flavor: str, board: dict) -> str | None:
    """Why its web would not turn the radio on or off now, or None."""
    if flavor == "v8":
        if not cfg_mode_advanced(cfg):
            return tr("Its web turns the radio on and off in Network → Interfaces → WLAN0, a "
                      "section only its advanced network configuration shows. Switch to it "
                      "first, here in Network → Configuration mode (the network does not "
                      "change by switching).")
        mlan = main_iface(cfg, "v8") if net_mode(cfg) == "bridge" else None
        if mlan is not None and mlan["devname"] == RADIO_DEVNAME:
            return tr("Its web does not let WLAN0 be disabled: the management is on it.")
        return None
    now = _v6_disabled(cfg)
    want = now ^ {RADIO_DEVNAME}
    if frozenset(want) not in _v6_offered(cfg, board):
        others = ", ".join(_ui_name(d) for d in sorted(now - {RADIO_DEVNAME}))
        return tr("Its web («Disable Network», on its Network page) disables one interface, "
                  "or LAN0 and LAN1 together (in SOHO mode, LAN1 and WLAN0): it does not "
                  "offer WLAN0 off together with {others}, which is disabled now.",
                  others=others)
    return None


def plan_radio(cfg: Config, flavor: str, on: bool) -> dict[str, str]:
    """The keys its web writes to turn the radio on or off (see radio_problem first)."""
    if flavor == "v6":
        now = _v6_disabled(cfg)
        return _v6_plan(cfg, now - {RADIO_DEVNAME} if on else now | {RADIO_DEVNAME})
    value = "enabled" if on else "disabled"
    n = _find(cfg, "netconf", devname=RADIO_DEVNAME)
    if n is not None:
        up = {"netconf.status": "enabled", f"netconf.{n}.up": value}
    else:              # (its createNetconf: as entry count()+1, which past a gap in their
        n = _next_index(cfg, "netconf")     # numbers is one in use; here, the next free one)
        up = {"netconf.status": "enabled", f"netconf.{n}.status": "enabled",
              f"netconf.{n}.devname": RADIO_DEVNAME, f"netconf.{n}.up": value,
              f"netconf.{n}.mtu": DEFAULT_MTU, f"netconf.{n}.autoip.status": "disabled"}
    return {k: v for k, v in up.items() if cfg.get(k) != v}
