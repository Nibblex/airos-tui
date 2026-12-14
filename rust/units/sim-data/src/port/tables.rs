//! The data of `airos_simulator/data.py` (AD-22 keeps it the simulator's only home for it): its
//! templates, tables and the small helpers that read them, in the Python's order, with its
//! values. A dict becomes a slice of pairs in its order; a computed list is computed as the
//! comprehension does. `BACKUP_PART_RE` and `PASSWORD_RE` stay with their callers, native code:
//! `device.py` uses both, `web8.py` uses `PASSWORD_RE` too.

use std::sync::LazyLock;

use serde_json::{Value, json};

use super::py;

/// A channel: control frequency, center frequency, width, maximum EIRP.
pub type Channel = (i64, i64, i64, i64);
/// A country: its name, its ISO code and its channels.
pub type Country = (&'static str, &'static str, Vec<Channel>);

pub const MAC: &str = "68D79A98FBFF";
pub const COMMON_CFG: &str = "\
users.status=enabled
users.1.status=enabled
users.1.name=ubnt
users.1.password=x
httpd.status=enabled
httpd.port=80
httpd.https.status=disabled
httpd.https.port=443
httpd.session.timeout=900
radio.status=enabled
radio.countrycode=484
radio.1.countrycode=484
radio.1.status=enabled
radio.1.devname=ath0
radio.1.mode=master
radio.1.txpower=20
radio.1.freq=5745
radio.1.chanbw=20
radio.1.dfs.status=enabled
radio.1.reg_obey=enabled
radio.1.obey=enabled
radio.1.antenna.id=1
radio.1.antenna.gain=16
radio.1.cable.loss=0
radio.1.ack.auto=disabled
radio.1.ackdistance=1500
wireless.status=enabled
wireless.1.status=enabled
wireless.1.devname=ath0
wireless.1.ssid=North-Tower
wireless.1.hide_ssid=disabled
wireless.1.security.type=none
wireless.1.mac_acl.status=disabled
wireless.1.mac_acl.policy=allow
wireless.1.l2_isolation=disabled
aaa.status=enabled
aaa.1.status=enabled
aaa.1.devname=ath0
aaa.1.ssid=North-Tower
aaa.1.wpa.mode=2
aaa.1.wpa.1.pairwise=CCMP
aaa.1.wpa.key.1.mgmt=WPA-PSK
aaa.1.wpa.psk=test-key-123
aaa.1.radius.auth.1.status=disabled
aaa.1.radius.acct.1.status=disabled
wpasupplicant.status=disabled
wpasupplicant.device.1.status=disabled
wpasupplicant.device.1.devname=ath0
wpasupplicant.profile.1.network.1.ssid=North-Tower
wpasupplicant.profile.1.network.1.psk=test-key-123
resolv.host.1.status=enabled
resolv.host.1.name=AP-North-Tower
resolv.nameserver.1.status=enabled
resolv.nameserver.1.ip=8.8.8.8
sshd.status=enabled
sshd.port=22
discovery.status=enabled
";
/// Network in bridge mode: the same structure as the web's template (ubnt.net.js).
pub const NET_BRIDGE: &str = "\
netmode=bridge
bridge.status=enabled
bridge.1.devname=br0
bridge.1.fd=1
bridge.1.port.1.devname=eth0
bridge.1.port.2.devname=ath0
bridge.1.stp.status=disabled
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=eth0
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.up=enabled
netconf.2.status=enabled
netconf.2.devname=ath0
netconf.2.ip=0.0.0.0
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.3.status=enabled
netconf.3.devname=br0
netconf.3.ip=192.168.1.20
netconf.3.netmask=255.255.255.0
netconf.3.up=enabled
netconf.3.role=mlan
netconf.3.autoip.status=enabled
dhcpc.status=disabled
dhcpc.1.status=disabled
dhcpc.1.devname=br0
dhcpc.1.fallback=192.168.1.20
dhcpc.1.fallback_netmask=255.255.255.0
route.status=enabled
route.1.status=enabled
route.1.devname=br0
route.1.gateway=192.168.1.1
route.1.ip=0.0.0.0
route.1.netmask=0
";
/// Network in router mode: WAN on eth0 with DHCP, LAN on br0 with a DHCP server and NAT.
pub const NET_ROUTER: &str = "\
netmode=router
bridge.status=enabled
bridge.1.devname=br0
bridge.1.port.1.devname=ath0
netconf.status=enabled
netconf.1.status=enabled
netconf.1.devname=eth0
netconf.1.ip=0.0.0.0
netconf.1.netmask=255.255.255.0
netconf.1.up=enabled
netconf.1.role=wan
netconf.2.status=enabled
netconf.2.devname=ath0
netconf.2.ip=0.0.0.0
netconf.2.netmask=255.255.255.0
netconf.2.up=enabled
netconf.3.status=enabled
netconf.3.devname=br0
netconf.3.ip=192.168.1.1
netconf.3.netmask=255.255.255.0
netconf.3.up=enabled
netconf.3.role=lan
dhcpc.status=enabled
dhcpc.1.status=enabled
dhcpc.1.devname=eth0
dhcpc.1.fallback=192.168.10.1
dhcpc.1.fallback_netmask=255.255.255.0
dhcpd.status=enabled
dhcpd.1.status=enabled
dhcpd.1.devname=br0
dhcpd.1.dnsproxy=enabled
dhcpd.1.lease_time=600
dhcpd.1.netmask=255.255.255.0
dhcpd.1.start=192.168.1.2
dhcpd.1.end=192.168.1.254
iptables.status=enabled
iptables.sys.status=enabled
iptables.sys.masq.status=enabled
iptables.sys.masq.1.status=enabled
iptables.sys.masq.1.devname=eth0
route.status=enabled
";
pub const V8_EXTRA: &str = concat!(
    "system.cfg.version=65547\nmac-telnetd.users.1.password=x\n",
    // discovery as in the factory /etc/system.cfg of airOS 8.7.19 (airOS 6 brings
    // no discovery.cdp.status: its web then shows wireless.1.addmtikie)
    "discovery.beacon.status=enabled\ndiscovery.cdp.status=disabled\n",
    "discovery.lldp.status=enabled\n",
    // UISP as a NanoStation 5AC with airOS 8.7.14 has it before any key ("-": none)
    "unms.status=disabled\nunms.uri=-\n",
    // the date settings with NTP off (a real 8.7.25 with it on: ntpclient.status and
    // ntpclient.1.status enabled, the same server, system.timezone=ART3)
    "ntpclient.1.server=0.ubnt.pool.ntp.org\nntpclient.1.status=disabled\n",
    "ntpclient.status=disabled\nsystem.date.status=disabled\nsystem.timezone=UTC\n",
    // the rest of the Services page as a NanoStation 5AC loco with 8.7.14 has it
    "snmp.community=public\nsnmp.status=disabled\nsshd.auth.passwd=enabled\n",
    "syslog.remote.port=514\nsyslog.remote.status=disabled\nsyslog.status=enabled\n",
    "telnetd.port=23\ntelnetd.status=disabled\n",
    // the rest of the System page as a NanoStation 5AC loco with 8.7.14 has it (its
    // web in Spanish there)
    "airview.status=enabled\ngui.language=en_US\nradio.1.ff_cap_rep=0\n",
    "system.airosx.prov.status=disabled\nsystem.autosend_crash_reports=disabled\n",
    "system.external.reset=enabled\nsystem.leds.nightmode=disabled\n",
    "users.2.gid=100\nusers.2.shell=/bin/false\nusers.2.status=disabled\n",
    "users.2.uid=100\n",
    // the ping watchdog as a LiteBeam 5AC with airOS 8.7.25 has it (never turned on)
    "pwdog.delay=300\npwdog.period=300\npwdog.retry=3\npwdog.status=disabled\n",
    // the rest of what the airOS 8 web saves for an access point PtMP
    "radio.1.ieee_mode=11acvht20\nradio.1.center.1.freq=5745\nradio.1.ptpmode=0\n",
    "radio.1.scanbw.status=disabled\nradio.1.scan_list.status=disabled\n",
    "radio.1.acktimeout=41\nradio.1.polling_11ac_11n_compat=1\n",
    "radio.1.polling_ff_flex=1\nradio.1.polling_ff_dur=0\n",
    "radio.1.polling_ff_dl_ratio=50\nradio.1.polling_ff_sta_rx_rssi_th=0\n",
    "radio.1.cmsbias=0\nradio.1.pollingpri=2\nradio.1.rx_sensitivity=-96\n",
    "radio.1.atpc.status=disabled\nradio.1.atpc.sta.status=enabled\n",
    "radio.1.atpc.threshold=36\nradio.1.rc_mode=0\nwireless.1.wds.status=enabled\n",
    "wireless.1.mcast.enhance=1\nwireless.1.ampdu.frames=32\n",
    "wireless.1.ampdu.status=enabled\nwireless.1.amsdu=3\nwireless.1.rate.mcs=-1\n",
    "wireless.1.rate.auto=enabled\naaa.1.radius.auth.1.port=1812\n",
    "aaa.1.radius.acct.1.port=1813\nwpasupplicant.device.1.profile=AUTO\n",
    "wpasupplicant.profile.1.name=AUTO\n",
    "wpasupplicant.profile.1.network.1.key_mgmt.1.name=WPA-PSK\n",
    "wpasupplicant.profile.1.network.1.pairwise.1.name=CCMP\n",
    "wpasupplicant.profile.1.network.1.proto.1.name=RSN\n",
    "wpasupplicant.profile.1.network.1.priority=100\n",
    "wpasupplicant.profile.1.network.2.priority=2\n",
    "wpasupplicant.profile.1.network.2.key_mgmt.1.name=NONE\n",
    "wpasupplicant.profile.1.network.2.status=disabled\n",
);
/// What link.cgi, advanced.cgi and ubnt.cgi of airOS 6 save for an access point.
pub const V6_EXTRA: &str = concat!(
    "system.cfg.version=65546\nradio.1.ieee_mode=11naht20\nradio.1.cwm.mode=0\n",
    "radio.1.cwm.enable=0\nradio.1.forbiasauto=0\nradio.1.acktimeout=31\n",
    "radio.1.rate.auto=enabled\nradio.1.rate.mcs=15\nradio.1.mcastrate=0\n",
    "radio.countrylicense=0\nradio.1.subsystemid=\nradio.1.polling=enabled\n",
    "radio.1.pollingnoack=0\nradio.1.pollingpri=\nradio.1.ampdu.status=enabled\n",
    "radio.1.ampdu.frames=32\nradio.1.ampdu.bytes=50000\nradio.1.rts=off\n",
    "system.eirp.status=disabled\nwireless.1.ap=\nwireless.1.wds.status=disabled\n",
    "wireless.1.autowds=disabled\nwireless.1.authmode=1\n",
    "wireless.1.scan_list.status=disabled\nwireless.1.scan_list.channels=\n",
    "wireless.1.mcast.enhance=2\nwireless.1.sens=0\n",
    "wireless.hideindoor.status=disabled\naaa.1.driver=madwifi\n",
    "aaa.1.br.devname=br0\naaa.1.radius.macacl.status=disabled\n",
    "ebtables.sys.status=enabled\nebtables.sys.arpnat.status=disabled\n",
    "ebtables.sys.eap.status=enabled\nebtables.sys.eap.1.status=enabled\n",
    "ebtables.sys.eap.1.devname=ath0\n",
);
/// --station: what each web saves when the same device becomes a station (WPA2-PSK).
#[rustfmt::skip]
pub static STATION: &[(i64, &[(&str, &str)])] = &[
    (8, &[
        ("radio.1.mode", "managed"), ("aaa.status", "disabled"), ("aaa.1.status", "disabled"),
        ("wpasupplicant.status", "enabled"), ("wpasupplicant.device.1.status", "enabled"),
        ("wireless.1.mac_acl.status", "disabled"), ("radio.1.atpc.status", "disabled"),
        ("wireless.1.mcast.enhance", "0"), ("radio.1.polling_ff_flex", "0"),
    ]),
    (6, &[
        ("radio.1.mode", "managed"), ("aaa.status", "disabled"), ("aaa.1.status", "disabled"),
        ("wpasupplicant.status", "enabled"), ("wpasupplicant.device.1.status", "enabled"),
        ("wpasupplicant.device.1.driver", "madwifi"),
        ("wpasupplicant.device.1.profile", "WPA-PSK"),
        ("wpasupplicant.profile.1.name", "WPA-PSK"),
        ("wpasupplicant.profile.1.network.1.key_mgmt.1.name", "WPA-PSK"),
        ("wpasupplicant.profile.1.network.1.proto.1.name", "RSN"),
        ("wpasupplicant.profile.1.network.1.pairwise.1.name", "CCMP"),
        ("wpasupplicant.profile.1.network.1.bssid", ""),
        ("wpasupplicant.profile.1.network.1.eap.1.status", "disabled"),
        ("ebtables.sys.arpnat.status", "enabled"), ("radio.1.polling", "disabled"),
    ]),
];
pub static FIRMWARE: &[(i64, &str)] = &[
    (8, "WA.ar934x.v8.7.19.48279.250811.0636"),
    (6, "XW.ar934x.v6.3.16.33429.240408.1736"),
];
pub static MODEL: &[(i64, &str)] = &[
    (8, "LiteBeam 5AC (simulated)"),
    (6, "NanoStation M5 (simulated)"),
];

#[rustfmt::skip]
pub static UI_LANGS: &[[(&str, &str); 2]] = &[
    [("lang", "Deutsch"), ("code", "de_DE")], [("lang", "English"), ("code", "en_US")],
    [("lang", "Español"), ("code", "sp_SP")], [("lang", "Français"), ("code", "fr_FR")],
    [("lang", "Italiano"), ("code", "it_IT")], [("lang", "Lietuviškai"), ("code", "lt_LT")],
    [("lang", "Polski"), ("code", "pl_PL")], [("lang", "Português"), ("code", "pt_PT")],
    [("lang", "Türk"), ("code", "tr_TR")], [("lang", "Česky"), ("code", "cz_CZ")],
    [("lang", "中文（简体）"), ("code", "zh_CN")],
];
/// board.info (the same keys ubnthal generates on the real device).
#[rustfmt::skip]
pub static BOARD: &[(i64, &[(&str, &str)])] = &[
    (8, &[
        ("board.name", "LiteBeam 5AC (simulated)"), ("board.sysid", "0xe7f9"), // (a Gen2's)
        ("radio.1.txpower.max", "25"),
        ("radio.1.txpower.min", "-4"), ("radio.1.chanbw", "10,20,30,40,50,60,80"),
        ("radio.1.ccode", "484"), ("radio.1.def_antenna", "1"), ("radio.1.antenna.1.id", "1"),
        ("radio.1.antenna.1.gain", "16"), ("radio.1.antenna.1.builtin", "1"),
        ("radio.1.antenna.1.name", "Built in - 16 dBi"), ("radio.1.antennas", "1"),
        ("radio.1.ieee_modes", "5"), ("radio.1.ptp_only", "1"), ("radio.1.ptmp_only", "1"),
        ("radio.1.ptp_sta", "1"), ("radio.1.ptmp_sta", "1"),
        ("board.netmodes", "7"), ("board.phycount", "1"), ("board.hwaddr", MAC),
        ("board.reboot", "40"), ("board.upgrade", "150"), ("board.required_fw_version", "524800"),
        // a Gen2 board, as a NanoStation 5AC loco: its 2.4 GHz management radio is left out
        // of the web (web_exclude); and, unlike it, the "External Reset" of the PoE adapter
        ("radio.2.ieee_modes", "10"), ("radio.2.web_exclude", "1"), ("feature.g2", "1"),
        ("feature.g3", "0"), ("feature.ext_reset", "1"), ("feature.poe_passthrough", "0"),
    ]),
    (6, &[
        ("board.name", "NanoStation M5 (simulated)"), ("radio.1.txpower.max", "27"),
        ("radio.1.txpower.min", "1"), ("radio.1.chanbw", "5,10,20,30,40"),
        ("radio.1.ccode", "484"), ("radio.1.def_antenna", "1"), ("radio.1.antenna.1.id", "1"),
        ("radio.1.antenna.1.gain", "16"), ("radio.1.antenna.1.builtin", "1"),
        ("radio.1.antenna.1.name", "Built in - 16 dBi"),
        ("board.netmodes", "7"), ("board.phycount", "2"),
    ]),
];
/// Sample channels for country 484: (control, center, width, maximum EIRP).
/// Illustrative values for testing, not the real regulations.
pub const LOW: [i64; 4] = [5180, 5200, 5220, 5240];
pub const HIGH: [i64; 4] = [5745, 5765, 5785, 5805];
#[rustfmt::skip]
pub static CHANNELS: LazyLock<Vec<Channel>> = LazyLock::new(|| {
    LOW.iter().map(|&f| (f, f, 20, 30))
        .chain(HIGH.iter().chain(&[5825]).map(|&f| (f, f, 20, 36)))
        .chain(LOW.iter().map(|&f| (f, if f < 5210 { 5190 } else { 5230 }, 40, 30)))
        .chain(HIGH.iter().map(|&f| (f, if f < 5775 { 5755 } else { 5795 }, 40, 36)))
        .chain(LOW.iter().map(|&f| (f, 5210, 80, 30)))
        .chain(HIGH.iter().map(|&f| (f, 5775, 80, 36)))
        .collect()
});

pub const DFS: [i64; 4] = [5500, 5520, 5540, 5560];
/// More countries, to change it: also illustrative. Spain (ETSI) only has the low band and
/// the DFS channels; it is one of the countries the airOS 8 web does not let you leave.
#[rustfmt::skip]
pub static COUNTRIES: LazyLock<Vec<(i64, Country)>> = LazyLock::new(|| {
    let us = CHANNELS.iter().map(|&(f, c, w, e)| (f, c, w, if f > 5700 { e } else { e + 6 }));
    let es = CHANNELS.iter().filter(|ch| ch.0 < 5300).map(|&(f, c, w, _)| (f, c, w, 23))
        .chain(DFS.iter().map(|&f| (f, f, 20, 30)))
        .chain(DFS.iter().map(|&f| (f, if f < 5530 { 5510 } else { 5550 }, 40, 30)));
    vec![
        (484, ("Mexico", "MX", CHANNELS.clone())),
        (840, ("United States", "US", us.collect())),
        (724, ("Spain", "ES", es.collect())),
    ]
});

/// `COUNTRIES.get(cc)`.
pub fn country(cc: i64) -> Option<&'static Country> {
    COUNTRIES
        .iter()
        .find(|(key, _)| *key == cc)
        .map(|(_, country)| country)
}

/// `COUNTRIES.get(cc, ("", "", []))[2]`: a country's channels, none for one it does not know.
pub fn channels(cc: i64) -> &'static [Channel] {
    country(cc).map_or(&[], |(_, _, channels)| channels)
}

/// `_cc`: `int(cc)`, or 0 where it raises `TypeError` or `ValueError`. An int beyond `i64`
/// (`py::INT_TOO_LARGE`) gives 0 too, as no country has it; a caller that reads 0 as "none"
/// (`_cc(...) or 484`) tells the two apart with `py::py_int_of`. The `OverflowError` of an
/// infinite float passes on, as in Python.
pub fn cc(cc: &Value) -> Result<i64, String> {
    match py::py_int_of(cc) {
        Err(e) if e.starts_with("TypeError: ") || e.starts_with("ValueError: ") => Ok(0),
        Err(e) if e == py::INT_TOO_LARGE => Ok(0),
        other => other,
    }
}

pub const SURVEY_TIME: f64 = 1.0;
/// The network around the device, for the web's network tools: made-up answers, the device is
/// the one that asks (nothing leaves this computer). Address: (name, ms of a ping, TTL).
#[rustfmt::skip]
pub static NEIGHBORS: &[(&str, (&str, f64, i64))] = &[
    ("192.168.1.1", ("gateway.lan", 0.62, 64)),
    ("192.168.1.21", ("client-north-01.lan", 1.84, 64)),
    ("100.64.0.1", ("core.isp.example.net", 6.4, 254)),
    ("8.8.8.8", ("dns.google", 14.3, 117)), ("1.1.1.1", ("one.one.one.one", 12.7, 57)),
];
/// Its station, the other end of a speed test.
pub const SPEEDTEST_PEER: &str = "192.168.1.21";
/// The leases its DHCP server gave (MAC, the host part of the IP from the range's start,
/// seconds left, name): what /api/dhcp-server/leases lists in router mode.
pub static LEASES: &[(&str, i64, i64, &str)] = &[
    ("00:15:6D:11:22:33", 98, 3561, "laptop-north"),
    ("F0:9F:C2:44:55:66", 99, 90061, "camera-gate"),
];
/// airView (/airviewdata.cgi), as a real 5 GHz Gen2 board gives it (8.7.14): its short-term grid
/// every 1.25 MHz from 5095.625 MHz, its ambient noise's every 5 MHz from 5097.5, its powers in
/// steps of 2 dB from -125 dBm. What it hears is made up: the noise, its own channel and, half
/// of the time, a neighbour around 5500 MHz.
pub static AV_ST: LazyLock<Vec<i64>> =
    LazyLock::new(|| (0..648).map(|i| 50956250 + 12500 * i).collect());
/// The ambient noise's grid (see `AV_ST`).
pub static AV_LT: LazyLock<Vec<i64>> =
    LazyLock::new(|| (0..161).map(|i| 50975000 + 50000 * i).collect());
/// Its instant frames.
pub const AV_FRAMES: i64 = 8;
/// The hours gathered (as the real one had).
pub const AV_HOURS: i64 = 11;

/// What a real 8.7.25 with its web in Spanish answers to /api/firewall/port-forward while port
/// forwarding is off (the English one is a guess: not seen on a device).
#[rustfmt::skip]
pub static PORTFW_OFF: &[(&str, &str)] = &[
    ("es", concat!(
        "El redireccionamiento de puertos está desactivado, no es posible mostrar ",
        "las reglas del redireccionamiento de puertos.",
    )),
    ("en", "Port forwarding is disabled, unable to show the port forwarding rules."),
];
#[rustfmt::skip]
pub static EB_PROTOS: &[(&str, &str)] =
    &[("0x0800", "IPv4"), ("0x86dd", "IPv6"), ("0x8100", "802_1Q"), ("0x0806", "ARP")];
#[rustfmt::skip]
pub static IP_PROTOS: &[(&str, &str)] =
    &[("1", "icmp"), ("6", "tcp"), ("17", "udp"), ("58", "ipv6-icmp")];
#[rustfmt::skip]
pub static IPT_PROTOS: &[(&str, &str)] =
    &[("ip", "all"), ("1", "icmp"), ("6", "tcp"), ("17", "udp"), ("tcp", "tcp"), ("udp", "udp")];
pub const IPT_HEADER: &str = concat!(
    " pkts bytes target     prot opt in     out     source               ",
    "destination         ",
);

/// `_ap`: one access point of the site survey, as the web's JSON lists it.
#[allow(clippy::too_many_arguments)] // the Python's parameters, in its order
#[rustfmt::skip]
fn ap(
    mac: &str, essid: &str, hostname: &str, airmax: bool, mode: &str, signal: i64, enc: &str,
    auth: &str, freq: &str, center: &str, chanbw: &str, ch: &str,
) -> Value {
    let ccmp = if auth.is_empty() { "" } else { "CCMP" };
    json!({"mac": mac, "essid": essid, "hostname": hostname, "ieee_mode": "802.11ac",
           "airmax_ie": if airmax { "enabled" } else { "" }, "airmax_mode": mode, "htcap": 0,
           "signal_level": signal.to_string(), "noise_level": "-95",
           "quality": format!("{}/94", signal + 96),
           "encryption": enc, "auth_suites": auth, "pairwise_ciphers": ccmp,
           "group_cipher": ccmp, "frequency": freq, "center1": center,
           "chanbw": chanbw, "channel": ch, "mode": "Master", "cell": "", "connected_clients": "",
           "max_clients": ""})
}

#[rustfmt::skip]
pub static SURVEY_APS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    vec![
        ap("68:D7:9A:11:22:30", "North-Tower", "North-Tower-AP", true, "ptmp", -62, "wpa2", "PSK",
           "5.745", "5755", "40", "149"),
        ap("68:D7:9A:11:22:40", "South-Link", "South-PtP", true, "ptp", -70, "wpa2", "802.1X",
           "5.18", "5210", "80", "36"),
        ap("00:11:22:33:44:55", "Cafe-WiFi", "", false, "", -80, "-", "", "5.2", "5200", "20",
           "40"),
        ap("68:D7:9A:11:22:50", "", "Hidden-AP", true, "ptmp", -75, "wpa2", "PSK", "5.765",
           "5765", "20", "153"),
    ]
});

/// Simulated PPPoE "provider": it accepts this user and this password, and no MPPE.
pub const PPPOE_USER: &str = "customer";
/// The password the simulated provider accepts (see `PPPOE_USER`).
pub const PPPOE_PASSWORD: &str = "secret";
/// The session the simulated provider gives.
#[rustfmt::skip]
pub static PPPOE_SESSION: &[(&str, &str)] = &[
    ("device", "ppp0"), ("name", PPPOE_USER), ("iplocal", "100.64.10.20"),
    ("ipremote", "100.64.0.1"), ("dns1", "100.64.0.53"), ("dns2", "100.64.0.54"),
];
/// pppinfo.cgi labels (airOS 6 translates them to the web's language).
#[rustfmt::skip]
pub static PPPINFO_LABELS: &[(&str, [&str; 8])] = &[
    ("en", ["Name", "Local IP Address", "Remote IP Address", "Primary DNS IP",
            "Secondary DNS IP", "Connection Time", "Bytes Transmitted", "Bytes Received"]),
    ("es", ["Nombre", "Dirección IP local", "Dirección IP remota", "DNS primario",
            "DNS secundario", "Tiempo de conexión", "Bytes transmitidos", "Bytes recibidos"]),
];

/// `_countdown`: airOS 6's secsToCountdown().
pub fn countdown(secs: i64) -> String {
    let (d, s) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let text = format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
    match d {
        0 => text,
        1 => format!("{d} day {text}"),
        _ => format!("{d} days {text}"),
    }
}
