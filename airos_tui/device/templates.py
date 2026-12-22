"""The network templates of the firmware: what each web loads when the network mode
changes (the sections it drops and the defaults of each mode)."""
from __future__ import annotations

# Its public names, and the _names that the Rust port needs: rust-anything bridges only these.
__all__ = ["NETMODE_SECTIONS", "NETMODE_TEMPLATES", "mode_sections", "mode_template"]


#
# Neither web changes the mode by touching single keys: they delete every network section
# and load the new mode's default configuration. The templates below are copied as they
# are from the firmware (airOS 6: defaultCfg in ubnt.net.js; airOS 8: the default-values
# module of its web). In router mode, "WAN" and "LAN" are replaced by interfaces depending
# on whether the antenna is an access point or a station and has one or two Ethernet
# ports. When saving, each web also makes a few adjustments (see switch_netmode).

# Sections each web deletes when changing the mode: airOS 6's switchNetmode() and, on
# airOS 8, those of removeNetSections() that come from the network model (the device name,
# SSH and the NAT modules are written again by other models with the same value).
NETMODE_SECTIONS = {
    "v6": ("bridge", "dhcpc", "dhcpd", "dhcprelay", "dnsmasq", "dhcp6c", "dhcp6d", "ebtables",
           "igmpproxy", "iptables", "ip6tables", "netconf", "ppp", "resolv.nameserver", "route",
           "route6", "tshaper"),
    "v8": ("netconf", "bridge", "vlan", "resolv.nameserver", "ppp", "dhcpc", "dhcpd",
           "dhcprelay", "dnsmasq", "dhcp6c", "dhcp6d", "ebtables", "iptables", "ip6tables",
           "route", "route6", "tshaper", "igmpproxy", "upnpd", "pppoe-relay"),
}

# Templates per mode, taken as they are from each firmware's web (v6.3.6 and v8.7.19,
# without the blank lines). "WAN" and "LAN" are the names replaced in router mode.
NETMODE_TEMPLATES = {
    "v6": {
        "bridge": """\
netmode=bridge
bridge.status=enabled
bridge.1.devname=br0
bridge.1.fd=1
bridge.1.port.1.devname=eth0
bridge.1.port.2.devname=ath0
bridge.1.port.3.devname=eth1
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=eth0
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.up=enabled
netconf.1.promisc=enabled
netconf.2.status=enabled
netconf.2.devname=ath0
netconf.2.ip=0.0.0.0
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.2.promisc=enabled
netconf.2.allmulti=enabled
netconf.3.status=enabled
netconf.3.devname=br0
netconf.3.ip=192.168.1.20
netconf.3.netmask=255.255.255.0
netconf.3.up=enabled
netconf.3.role=mlan
netconf.4.status=enabled
netconf.4.devname=eth1
netconf.4.ip=0.0.0.0
netconf.4.netmask=255.255.255.0
netconf.4.up=enabled
netconf.4.promisc=enabled
route.status=enabled
route.1.status=enabled
route.1.devname=br0
route.1.gateway=192.168.1.1
route.1.ip=0.0.0.0
route.1.netmask=0
ebtables.status=enabled
ebtables.sys.status=enabled
ebtables.sys.arpnat.status=disabled
ebtables.sys.arpnat.1.status=enabled
ebtables.sys.arpnat.1.devname=ath0
ebtables.sys.eap.status=disabled
ebtables.sys.eap.1.status=enabled
ebtables.sys.eap.1.devname=ath0
""",
        "router_no_bridge": """\
netmode=router
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=WAN
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.promisc=enabled
netconf.1.up=enabled
netconf.1.role=wan
netconf.2.status=enabled
netconf.2.devname=LAN
netconf.2.ip=192.168.1.1
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.2.promisc=enabled
netconf.2.role=lan
bridge.status=disabled
dhcpc.status=enabled
dhcpc.1.status=enabled
dhcpc.1.devname=WAN
dhcpc.1.fallback=192.168.10.1
""",
        "router_with_bridge": """\
netmode=router
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=WAN
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.promisc=enabled
netconf.1.up=enabled
netconf.1.role=wan
netconf.2.status=enabled
netconf.2.devname=LAN
netconf.2.ip=192.168.1.1
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.2.promisc=enabled
netconf.2.role=lan
netconf.3.status=enabled
netconf.3.devname=eth0
netconf.3.ip=0.0.0.0
netconf.3.netmask=255.255.255.0
netconf.3.up=enabled
netconf.3.promisc=enabled
netconf.3.role=bridge_port
netconf.4.status=enabled
netconf.4.devname=eth1
netconf.4.ip=0.0.0.0
netconf.4.netmask=255.255.255.0
netconf.4.up=enabled
netconf.4.promisc=enabled
netconf.4.role=bridge_port
dhcpc.status=enabled
dhcpc.1.status=enabled
dhcpc.1.devname=WAN
dhcpc.1.fallback=192.168.10.1
bridge.status=enabled
bridge.1.devname=br0
bridge.1.fd=1
bridge.1.port.1.devname=eth0
bridge.1.port.2.devname=eth1
""",
        "soho": """\
netmode=soho
bridge.status=enabled
bridge.1.devname=br0
bridge.1.fd=1
bridge.1.port.1.devname=ath0
bridge.1.port.2.devname=eth1
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=eth0
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.promisc=enabled
netconf.1.up=enabled
netconf.1.role=wan
netconf.2.status=enabled
netconf.2.devname=ath0
netconf.2.ip=0.0.0.0
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.2.promisc=enabled
netconf.3.status=enabled
netconf.3.devname=br0
netconf.3.ip=192.168.1.1
netconf.3.netmask=255.255.255.0
netconf.3.up=enabled
netconf.3.role=lan
netconf.4.devname=eth1
netconf.4.ip=0.0.0.0
netconf.4.netmask=255.255.255.0
netconf.4.up=enabled
dhcpd.status=enabled
dhcpd.1.status=enabled
dhcpd.1.devname=br0
dhcpd.1.dnsproxy=enabled
dhcpd.1.lease_time=600
dhcpd.1.netmask=255.255.255.0
dhcpd.1.start=192.168.1.2
dhcpd.1.end=192.168.1.254
dhcpc.status=enabled
dhcpc.1.status=enabled
dhcpc.1.devname=eth0
dhcpc.1.fallback=192.168.10.1
iptables.status=enabled
iptables.sys.status=enabled
iptables.sys.masq.status=enabled
iptables.sys.masq.1.status=enabled
iptables.sys.masq.1.devname=eth0
iptables.sys.mgmt.status=enabled
iptables.sys.mgmt.1.status=enabled
iptables.sys.mgmt.1.devname=eth0
ip6tables.sys.mgmt.status=enabled
ip6tables.sys.mgmt.1.status=enabled
ip6tables.sys.mgmt.1.devname=eth0
ebtables.status=enabled
ebtables.sys.status=enabled
ebtables.sys.arpnat.status=disabled
ebtables.sys.arpnat.1.status=enabled
ebtables.sys.arpnat.1.devname=ath0
ebtables.sys.eap.status=disabled
ebtables.sys.eap.1.status=enabled
ebtables.sys.eap.1.devname=ath0
""",
    },
    "v8": {
        "bridge": """\
bridge.status=enabled
bridge.1.devname=br0
bridge.1.fd=1
bridge.1.port.1.devname=eth0
bridge.1.port.2.devname=ath0
bridge.1.port.3.devname=eth1
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=eth0
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.up=enabled
netconf.1.promisc=enabled
netconf.2.status=enabled
netconf.2.devname=ath0
netconf.2.ip=0.0.0.0
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.2.promisc=enabled
netconf.2.allmulti=enabled
netconf.3.status=enabled
netconf.3.devname=br0
netconf.3.ip=192.168.1.20
netconf.3.netmask=255.255.255.0
netconf.3.up=enabled
netconf.3.role=mlan
netconf.3.ip6.status=enabled
netconf.4.status=enabled
netconf.4.devname=eth1
netconf.4.ip=0.0.0.0
netconf.4.netmask=255.255.255.0
netconf.4.up=enabled
netconf.4.promisc=enabled
route.status=enabled
route.1.status=enabled
route.1.devname=br0
route.1.gateway=192.168.1.1
route.1.ip=0.0.0.0
route.1.netmask=0
""",
        "router_no_bridge": """\
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=WAN
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.promisc=enabled
netconf.1.up=enabled
netconf.1.role=wan
netconf.1.ip6.status=enabled
netconf.2.status=enabled
netconf.2.devname=LAN
netconf.2.ip=192.168.1.1
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.2.promisc=enabled
netconf.2.role=lan
netconf.2.ip6.status=enabled
bridge.status=disabled
dhcpc.status=enabled
dhcpc.1.status=enabled
dhcpc.1.devname=WAN
dhcpc.1.fallback=192.168.10.1
bridge.status=enabled
bridge.1.devname=br0
bridge.1.fd=1
bridge.1.port.1.devname=ath0
route.status=enabled
route.1.status=enabled
route.1.devname=br0
route.1.gateway=192.168.1.1
route.1.ip=0.0.0.0
route.1.netmask=0
""",
        "router_with_bridge": """\
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=WAN
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.promisc=enabled
netconf.1.up=enabled
netconf.1.role=wan
netconf.1.ip6.status=enabled
netconf.2.status=enabled
netconf.2.devname=LAN
netconf.2.ip=192.168.1.1
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.2.promisc=enabled
netconf.2.role=lan
netconf.2.ip6.status=enabled
netconf.3.status=enabled
netconf.3.devname=eth0
netconf.3.ip=0.0.0.0
netconf.3.netmask=255.255.255.0
netconf.3.up=enabled
netconf.3.promisc=enabled
netconf.3.role=bridge_port
netconf.4.status=enabled
netconf.4.devname=eth1
netconf.4.ip=0.0.0.0
netconf.4.netmask=255.255.255.0
netconf.4.up=enabled
netconf.4.promisc=enabled
netconf.4.role=bridge_port
dhcpc.status=enabled
dhcpc.1.status=enabled
dhcpc.1.devname=WAN
dhcpc.1.fallback=192.168.10.1
bridge.status=enabled
bridge.1.devname=br0
bridge.1.fd=1
bridge.1.port.1.devname=ath0
bridge.status=enabled
bridge.2.devname=br1
bridge.2.fd=1
bridge.2.port.1.devname=eth0
bridge.2.port.2.devname=eth1
""",
        "soho": """\
bridge.status=enabled
bridge.1.devname=br0
bridge.1.fd=1
bridge.1.port.1.devname=ath0
bridge.1.port.2.devname=eth1
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=eth0
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.promisc=enabled
netconf.1.up=enabled
netconf.1.role=wan
netconf.2.status=enabled
netconf.2.devname=ath0
netconf.2.ip=0.0.0.0
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.2.promisc=enabled
netconf.3.status=enabled
netconf.3.devname=br0
netconf.3.ip=192.168.1.1
netconf.3.netmask=255.255.255.0
netconf.3.up=enabled
netconf.3.role=lan
netconf.4.devname=eth1
netconf.4.ip=0.0.0.0
netconf.4.netmask=255.255.255.0
netconf.4.up=enabled
dhcpd.status=enabled
dhcpd.1.status=enabled
dhcpd.1.devname=br0
dhcpd.1.dnsproxy=enabled
dhcpd.1.lease_time=600
dhcpd.1.netmask=255.255.255.0
dhcpd.1.start=192.168.1.2
dhcpd.1.end=192.168.1.254
dhcpc.status=enabled
dhcpc.1.status=enabled
dhcpc.1.devname=eth0
dhcpc.1.fallback=192.168.10.1
iptables.status=enabled
iptables.sys.status=enabled
iptables.sys.masq.status=enabled
iptables.sys.masq.1.status=enabled
iptables.sys.masq.1.devname=eth0
""",
    },
}


# What the other modules read them through, and the Rust port gives them with: rust-anything
# bridges functions, not data.

def mode_sections(web: str) -> tuple[str, ...]:
    """The sections that a web ("v6" or "v8") deletes when the mode changes."""
    return NETMODE_SECTIONS[web]


def mode_template(web: str, mode: str) -> str:
    """The template of one of a web's modes, as its firmware has it."""
    return NETMODE_TEMPLATES[web][mode]
