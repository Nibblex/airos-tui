//! airOS 6's Wireless page: its state, as link.cgi, advanced.cgi, ubnt.cgi and macacl.cgi start from
//! it, and what the POST of each of the four writes.

use airos_tui_core_config::port::config::{Config, cfg_def, freqs, indices};
use airos_tui_core_config::port::py;
use airos_tui_device_limits::port::limits::{board_antennas, v6_active_antenna};
use airos_tui_device_network::port::network::net_mode;
use serde_json::{Map, Value, json};

use super::radio::{v6_ack_timings, v6_band_a, v6_country, v6_fast_clock, v6_full_mode};
use super::tables::{ACL_KEY_RE, LIGHT_HALF, MAC_RE, V6_PAIRWISE, beside, etsi};
use super::text::{
    State, board_number, board_text, cfg_number, field, join, list, number, rule_text, rules,
    slice, switch, text, yes,
};

/// The station's profile.
const PROFILE: &str = "wpasupplicant.profile.1.network.1.";
/// The most peers of a repeater.
const PEERS: usize = 6;
/// Switzerland: its page treats it as the ETSI's countries.
const SWITZERLAND: i64 = 756;

/// `_cfg_def(cfg, key, default) == "enabled"`.
fn enabled(cfg: &Config, key: &str, default: &str) -> bool {
    cfg_def(cfg, key, default) == "enabled"
}

/// `cfg.get(f"wireless.1.wds.{i}.peer") or ""`, from 1 to 6.
fn peers(cfg: &Config) -> [&str; PEERS] {
    let key = |i| format!("wireless.1.wds.{}.peer", i + 1);
    std::array::from_fn(|i| cfg_def(cfg, &key(i), ""))
}

/// `_v6_wmode`, `cfg_get_wmode()`: `ap`, `aprepeater` (WDS with peers or automatic WDS) or `sta`.
fn wmode(cfg: &Config) -> &'static str {
    let mode = cfg_def(cfg, "radio.1.mode", "managed").to_lowercase();
    if mode != "master" {
        return "sta";
    }
    let repeats = cfg.get("wireless.1.autowds") == Some("enabled")
        || peers(cfg).iter().any(|peer| !peer.is_empty());
    if repeats && enabled(cfg, "wireless.1.wds.status", "disabled") {
        "aprepeater"
    } else {
        "ap"
    }
}

/// `_v6_wpa_in_cfg`: an access point with WPA (`cfg_get_security()` of an AP).
fn wpa_in_cfg(cfg: &Config) -> bool {
    !cfg_def(cfg, "wireless.1.security.type", "none").starts_with("wep")
        && enabled(cfg, "aaa.status", "disabled")
        && enabled(cfg, "aaa.1.status", "enabled")
        && !["0", ""].contains(&cfg_def(cfg, "aaa.1.wpa.mode", "1"))
}

/// What the page shows of the access point's or the station's security.
struct Security<'a> {
    kind: String,
    auth: &'a str,
    psk: &'a str,
}

fn security<'a>(cfg: &'a Config, ap: bool) -> Security<'a> {
    let own = |key: &str, default: &'a str| cfg_def(cfg, &format!("{PROFILE}{key}"), default);
    let psk = |cfg: &'a Config, default| cfg_def(cfg, "aaa.1.wpa.psk", default);
    let (on, proto, pairwise, auth, psk) = if ap {
        (
            enabled(cfg, "aaa.status", "disabled") && enabled(cfg, "aaa.1.status", "enabled"),
            cfg_def(cfg, "aaa.1.wpa.mode", "1"),
            cfg_def(cfg, "aaa.1.wpa.1.pairwise", "TKIP CCMP"),
            cfg_def(cfg, "aaa.1.wpa.key.1.mgmt", "WPA-PSK"),
            psk(cfg, own("psk", "")),
        )
    } else {
        (
            enabled(cfg, "wpasupplicant.status", "disabled")
                && enabled(cfg, "wpasupplicant.device.1.status", "enabled"),
            own("proto.1.name", "WPA"),
            own("pairwise.1.name", "TKIP CCMP"),
            own("key_mgmt.1.name", "WPA-PSK"),
            own("psk", psk(cfg, "")),
        )
    };
    let kind = cfg_def(cfg, "wireless.1.security.type", "none");
    let kind = if kind.starts_with("wep") {
        "wep".to_owned()
    } else if on && !["0", ""].contains(&proto) {
        let wpa = if ["RSN", "2"].contains(&proto) {
            "wpa2"
        } else {
            "wpa"
        };
        let cipher = match pairwise {
            "TKIP" => "tkip",
            "CCMP" => "aes",
            _ => "",
        };
        format!("{wpa}{cipher}")
    } else {
        kind.to_owned()
    };
    // (what the select can send)
    let auth = if auth == "WPA-EAP" { auth } else { "WPA-PSK" };
    Security { kind, auth, psk }
}

/// `_v6_wireless_state`.
pub fn state(cfg: &Config, board: &Map<String, Value>) -> Result<State, String> {
    let d = |key: &str| cfg_def(cfg, key, "");
    // `_int(…) or default`
    let number = |key: &str, default| {
        let n = cfg_number(cfg, key).filter(|&n| n != 0);
        n.unwrap_or(default)
    };
    let is_on = |key: &str| enabled(cfg, key, "");
    let mut wmode = wmode(cfg);
    let ap = wmode != "sta";
    let band_a = v6_band_a(cfg, board);
    if wmode == "aprepeater" && wpa_in_cfg(cfg) {
        wmode = "ap"; // link.cgi shows it as an access point (WPA has no WDS peers)
    }
    let full = cfg_def(cfg, "radio.1.ieee_mode", "11nght").to_lowercase();
    let ieee = match slice(&full, 0, 6) {
        known @ ("11naht" | "11nght") => known,
        _ if band_a => "11naht",
        _ => "11nght",
    };
    // Without one (as its factory configuration), link.cgi asks the radio (iwpriv get_chanbw): an
    // access point's width is its mode's; a station's 20 it shows as 40 (Automatic 20/40).
    let (width, ext) = (slice(&full, 6, 8), slice(&full, 8, usize::MAX));
    let wide = width == "40";
    let chanbw = number("radio.1.chanbw", if wide || !ap { 40 } else { 20 });
    let country = v6_country(cfg, board)?;
    let (antenna, gain) = v6_active_antenna(cfg, board)?;
    let antennas = board_antennas(board)?;
    let builtin = antennas.iter().any(|a| a.id == antenna && a.builtin);
    let has_builtin = antennas.iter().any(|a| a.builtin);
    let fixed = board_number(board, "radio.1.ccode_fixed")? == Some(1);
    let first_run = d("system.eirp.status").is_empty();
    let eirp = match d("system.eirp.status") {
        "" => switch(!has_builtin),
        eirp => eirp,
    };
    // `obey_of(obey_default)`
    let default = switch(!fixed && has_builtin);
    let obeys = is_on("radio.1.reg_obey") && enabled(cfg, "radio.1.obey", default);
    // (country 764: force_obey_regulatory())
    let obey = country == 764 || (obeys && !(first_run && !has_builtin));
    let dfs = match cfg_def(cfg, "radio.1.dfs.status", "dummy") {
        "dummy" | "" => obeys,
        dfs => dfs == "enabled",
    };
    let distance = if d("radio.1.ackdistance").is_empty() {
        // cfg_get_ackdistance(), from its ACK timeout
        let (base, _) = v6_ack_timings(&full, chanbw, v6_fast_clock(board)?);
        let ack = number("radio.1.acktimeout", 0).saturating_sub(base);
        ack.max(0).saturating_mul(LIGHT_HALF)
    } else {
        number("radio.1.ackdistance", 0)
    };
    let mut power = number("radio.1.txpower", 0);
    if let Some(most) = board_number(board, "radio.1.txpower.max")? {
        power = power.min(most);
    }
    let Security { kind, auth, psk } = security(cfg, ap);
    let mut rules = Vec::new();
    for n in indices(cfg, "wireless.1.mac_acl")? {
        // ubnt.cfg.js: invalid ones go away
        let rule = format!("wireless.1.mac_acl.{n}");
        let mac = d(&format!("{rule}.mac"));
        if MAC_RE.is_match(mac) {
            let on = enabled(cfg, &format!("{rule}.status"), "enabled");
            let comment = d(&format!("{rule}.comment"));
            rules.push(json!({"idx": n, "mac": mac, "on": on, "comment": comment}));
        }
    }
    let sens = number("wireless.1.sens", 0).saturating_sub(96);
    let polling = is_on("radio.1.polling");
    let profile = |key: &str, default| cfg_def(cfg, &format!("{PROFILE}{key}"), default);
    let macclone = !ap && is_on("wireless.1.macclone") && net_mode(cfg) == "bridge";
    let hideindoor =
        band_a && (etsi(country) || country == SWITZERLAND) && is_on("wireless.hideindoor.status");
    let ext = if wide && ["plus", "minus"].contains(&ext) {
        ext
    } else {
        ""
    };
    let wep = match cfg_def(cfg, "wireless.1.security.type", "wep64") {
        "none" => "wep64",
        kind => kind,
    };
    let mac_pass = match d("aaa.1.radius.macacl.password.status") {
        "" => "enabled",
        status => status,
    };
    let eap = if ap {
        "TTLS"
    } else {
        profile("eap.1.name", "TTLS")
    };
    let rts = match cfg_def(cfg, "radio.1.rts", "off") {
        "off" | "" => None,
        _ => cfg_number(cfg, "radio.1.rts"),
    };
    let no_ack = cfg.get("radio.1.pollingnoack") == Some("1") || is_on("radio.1.airsync.status");
    let fields = [
        ("wmode6", json!(wmode)),
        ("ap", json!(ap)),
        ("band_a", json!(band_a)),
        ("wds", json!(is_on("wireless.1.wds.status"))),
        ("macclone", json!(macclone)),
        ("autowds", json!(is_on("wireless.1.autowds"))),
        ("peers", json!(peers(cfg))),
        ("ssid", json!(cfg_def(cfg, "wireless.1.ssid", "UBNT"))),
        ("hide_ssid", json!(is_on("wireless.1.hide_ssid"))),
        ("hideindoor", json!(hideindoor)),
        ("ap_mac", json!(d("wireless.1.ap"))),
        ("country", json!(country)),
        ("ieee", json!(ieee)),
        ("chanbw", json!(chanbw)),
        ("ext", json!(ext)),
        ("freq", json!(number("radio.1.freq", 0))),
        ("scan_on", json!(is_on("wireless.1.scan_list.status"))),
        (
            "scan",
            json!(freqs(cfg.get("wireless.1.scan_list.channels"))),
        ),
        ("antenna", json!(antenna)),
        ("gain", json!(gain)),
        (
            "loss",
            json!(if builtin {
                0
            } else {
                number("radio.1.cable.loss", 0)
            }),
        ),
        ("power", json!(power)),
        ("obey", json!(obey)),
        ("eirp_status", json!(eirp)),
        ("dfs_on", json!(dfs)),
        ("distance", json!(distance)),
        ("ack_auto", json!(is_on("radio.1.ack.auto"))),
        ("rate", json!(cfg_def(cfg, "radio.1.rate.mcs", "15"))),
        (
            "rate_auto",
            json!(cfg_def(cfg, "radio.1.rate.auto", "enabled")),
        ),
        ("mcast_rate", json!(number("radio.1.mcastrate", 0))),
        ("authtype", json!(cfg_def(cfg, "wireless.1.authmode", "1"))),
        ("security", json!(kind)),
        ("wpa_auth", json!(auth)),
        ("psk", json!(psk)),
        ("wep_key_length", json!(wep)),
        ("radius_ip", json!(d("aaa.1.radius.auth.1.ip"))),
        (
            "radius_port",
            json!(cfg_def(cfg, "aaa.1.radius.auth.1.port", "1812")),
        ),
        (
            "radius_secret",
            json!(cfg_def(cfg, "aaa.1.radius.auth.1.secret", "secret")),
        ),
        ("acct_on", json!(is_on("aaa.1.radius.acct.1.status"))),
        ("acct_ip", json!(d("aaa.1.radius.acct.1.ip"))),
        (
            "acct_port",
            json!(cfg_def(cfg, "aaa.1.radius.acct.1.port", "1813")),
        ),
        (
            "acct_secret",
            json!(cfg_def(cfg, "aaa.1.radius.acct.1.secret", "secret")),
        ),
        ("radius_mac_on", json!(is_on("aaa.1.radius.macacl.status"))),
        ("radius_mac_format", json!(d("aaa.1.radius.macacl.format"))),
        ("radius_mac_pass", json!(mac_pass)),
        ("eap_method", json!(eap)),
        ("eap_inner", json!(profile("phase2", "auth=MSCHAPV2"))),
        ("eap_user", json!(profile("identity", ""))),
        (
            "eap_anon",
            json!(profile("anonymous_identity", "anonymous@myisp.com")),
        ),
        ("eap_pass", json!(profile("password", ""))),
        ("acl_on", json!(is_on("wireless.1.mac_acl.status"))),
        (
            "acl_policy",
            json!(cfg_def(cfg, "wireless.1.mac_acl.policy", "allow")),
        ),
        ("acl_rules", json!(rules)),
        // advanced.cgi
        ("rts", json!(rts)),
        (
            "aggr_on",
            json!(enabled(cfg, "radio.1.ampdu.status", "enabled")),
        ),
        ("aggr_frames", json!(number("radio.1.ampdu.frames", 32))),
        ("aggr_bytes", json!(number("radio.1.ampdu.bytes", 50000))),
        (
            "mcast_data",
            json!(enabled(cfg, "netconf.2.allmulti", "enabled")),
        ),
        ("isolation", json!(is_on("wireless.1.l2_isolation"))),
        (
            "mcast_enh",
            json!(cfg.get("wireless.1.mcast.enhance") != Some("0")),
        ),
        ("rx_sens", json!(Some(sens).filter(|&sens| sens > -96))),
        ("autoack_disabled", json!(polling && ap && no_ack)),
        // ubnt.cgi
        ("polling", json!(polling)),
        ("airselect", json!(number("radio.1.polling_fh", 0) != 0)),
        ("sta_priority", json!(d("radio.1.pollingpri"))),
    ];
    let fields = fields.into_iter();
    Ok(fields
        .map(|(field, value)| (field.to_owned(), value))
        .collect())
}

/// `str(state[key])`.
fn str_of(st: &State, key: &str) -> Result<String, String> {
    field(st, key).map(py::py_str)
}

/// Whether the page is a station's, not an access point's or a repeater's.
fn is_station(st: &State) -> Result<bool, String> {
    Ok(*field(st, "wmode6")? == "sta")
}

/// `_v6_put_ack`, `set_ack_distance()`: the timeout grows a microsecond every 150 m, from 21 µs (43
/// in 802.11b: its long slot).
fn put_ack(cfg: &mut Config, distance: i64, ieee: &str) {
    let base = if ["b", "2"].contains(&ieee) { 43 } else { 21 };
    let ack = distance.div_euclid(LIGHT_HALF).saturating_add(base);
    cfg.set("radio.1.ackdistance", &distance.to_string());
    cfg.set("radio.1.acktimeout", &ack.to_string());
}

/// `V6_SAVERS[page]`: what the POST of that page writes, with the whole form.
pub fn save(
    cfg: &mut Config,
    st: &State,
    board: &Map<String, Value>,
    page: &str,
) -> Result<(), String> {
    match page {
        "link" => save_link(cfg, st, board),
        "advanced" => save_advanced(cfg, st),
        "airmax" => save_airmax(cfg, st),
        "acl" => save_acl(cfg, st),
        _ => Err(format!("KeyError: {}", py::py_repr(&page.into()))),
    }
}

/// `_v6_save_link`: link.cgi (the Wireless page).
fn save_link(cfg: &mut Config, st: &State, board: &Map<String, Value>) -> Result<(), String> {
    let wmode = text(st, "wmode6")?;
    let (ap, repeater) = (wmode != "sta", wmode == "aprepeater");
    let ieee = v6_full_mode(st)?;
    let wds = repeater || yes(st, "wds")?;
    let macclone = !ap && !yes(st, "wds")? && yes(st, "macclone")?;
    // set_wmode()
    if wds || macclone || ap {
        cfg.set("ebtables.sys.arpnat.status", "disabled");
    } else {
        cfg.set("ebtables.sys.status", "enabled");
        cfg.set("ebtables.sys.arpnat.status", "enabled");
    }
    cfg.set("wireless.1.wds.status", switch(wds));
    cfg.set("radio.1.mode", if ap { "master" } else { "managed" });
    if ap {
        cfg.set("radio.1.freq", &number(st, "freq")?.to_string());
    }
    cfg.set("wireless.1.ssid", text(st, "ssid")?);
    // set_country()
    let country = number(st, "country")?;
    let (code, license) = if country == 2124 {
        (124, "124")
    } else {
        (country, "0")
    };
    cfg.set("radio.countrylicense", license);
    cfg.set("radio.countrycode", &code.to_string());
    cfg.set("radio.1.countrycode", &code.to_string());
    let subsystem = board_text(board, "radio.1.subsystemid")?;
    cfg.set("radio.1.subsystemid", subsystem);
    // set_obey()
    let obey = switch(yes(st, "obey")?);
    cfg.delete("radio.1.regulatory");
    cfg.set("radio.1.reg_obey", obey);
    cfg.set("radio.1.obey", obey);
    cfg.set("system.eirp.status", text(st, "eirp_status")?);
    let least = board_number(board, "radio.1.txpower.min")?;
    let power = number(st, "power")?.max(least.unwrap_or(i64::MIN));
    cfg.set("radio.1.txpower", &power.to_string());
    let cwm = match ieee.contains("ht40") {
        true if ap => "2",
        true => "1",
        false => "0",
    };
    cfg.set("radio.1.cwm.mode", cwm);
    let bias = if ieee.contains("11ng") { "1" } else { "0" };
    cfg.set("radio.1.forbiasauto", bias);
    cfg.set("radio.1.cwm.enable", "0");
    cfg.set("radio.1.ieee_mode", &ieee);
    if yes(st, "band_a")? {
        let forced = etsi(country) || country == SWITZERLAND;
        let dfs = forced || yes(st, "dfs_on")?;
        cfg.set("radio.1.dfs.status", switch(dfs));
    }
    put_ack(cfg, number(st, "distance")?, &ieee);
    let auto = match text(st, "rate_auto")? {
        "" => "disabled",
        auto => auto,
    };
    cfg.set("radio.1.rate.auto", auto);
    cfg.set("radio.1.rate.mcs", &str_of(st, "rate")?);
    cfg.set("radio.1.mcastrate", &number(st, "mcast_rate")?.to_string());
    cfg.set("radio.1.chanbw", &number(st, "chanbw")?.to_string());
    let mut kind = str_of(st, "authtype")?;
    if kind.is_empty() {
        kind = "1".to_owned();
    }
    cfg.set("wireless.1.authmode", &kind);
    cfg.set("radio.1.antenna.id", &number(st, "antenna")?.to_string());
    cfg.set("radio.1.antenna.gain", &number(st, "gain")?.to_string());
    cfg.set("radio.1.cable.loss", &number(st, "loss")?.to_string());
    let scan = switch(yes(st, "scan_on")?);
    cfg.set("wireless.1.scan_list.status", scan);
    let scan = join(list(st, "scan")?);
    cfg.set("wireless.1.scan_list.channels", &scan);
    let indoor = switch(yes(st, "hideindoor")?);
    cfg.set("wireless.hideindoor.status", indoor);
    if !ap {
        cfg.set("wireless.1.ap", text(st, "ap_mac")?);
        cfg.set("wireless.1.hide_ssid", "disabled");
        return put_security(cfg, st);
    }
    cfg.set("wireless.1.ap", "");
    cfg.set("wireless.1.hide_ssid", switch(yes(st, "hide_ssid")?));
    let autowds = repeater && yes(st, "autowds")?;
    cfg.set("wireless.1.autowds", switch(autowds));
    for i in 0..PEERS {
        let peer = if repeater { peer(st, i)? } else { "" };
        cfg.set(&format!("wireless.1.wds.{}.peer", i + 1), peer);
    }
    let acl = switch(yes(st, "acl_on")?);
    cfg.set("wireless.1.mac_acl.status", acl);
    let deny = *field(st, "acl_policy")? == "deny";
    let policy = if deny { "deny" } else { "allow" };
    cfg.set("wireless.1.mac_acl.policy", policy);
    put_security(cfg, st)
}

/// `state["peers"][i]`.
fn peer(st: &State, i: usize) -> Result<&str, String> {
    let peer = list(st, "peers")?.get(i);
    let peer = peer.ok_or("IndexError: list index out of range")?;
    let kind = || format!("TypeError: a peer is a text, not {}", py::py_type(peer));
    peer.as_str().ok_or_else(kind)
}

/// `_v6_any_on`, `get_wpasupplicant_status()` and `get_aaa_status()`: `section` is enabled if its
/// radio 1 or 2 is.
fn put_any(cfg: &mut Config, section: &str, entry: &str) {
    let on = [1, 2].map(|i| enabled(cfg, &format!("{entry}.{i}.status"), "disabled"));
    let on = switch(on.contains(&true));
    cfg.set(&format!("{section}.status"), on);
}

/// Radio 1 without the access point's WPA (hostapd).
fn aaa_off(cfg: &mut Config) {
    cfg.set("aaa.1.status", "disabled");
    put_any(cfg, "aaa", "aaa");
}

/// Radio 1 without the station's WPA (wpa_supplicant).
fn wpasupplicant_off(cfg: &mut Config) {
    cfg.set("wpasupplicant.device.1.status", "disabled");
    put_any(cfg, "wpasupplicant", "wpasupplicant.device");
}

/// `_v6_put_security`: `set_security()` and then `set_wpa_ap()`, `set_wpa_sta()` or
/// `set_radius_macacl()`.
fn put_security(cfg: &mut Config, st: &State) -> Result<(), String> {
    let (kind, ap) = (text(st, "security")?, !is_station(st)?);
    if ["wep", "wep64", "wep128"].contains(&kind) {
        let length = if kind == "wep" {
            text(st, "wep_key_length")?
        } else {
            kind
        };
        cfg.set("wireless.1.security.type", length);
        wpasupplicant_off(cfg);
        aaa_off(cfg);
        return Ok(()); // the WEP keys go as they are (airos-tui does not offer WEP)
    }
    if !kind.starts_with("wpa") {
        cfg.set("wireless.1.security.type", "none");
        aaa_off(cfg);
        wpasupplicant_off(cfg);
        cfg.set("ebtables.sys.eap.status", "disabled");
        return if ap { radius_macacl(cfg, st) } else { Ok(()) };
    }
    let pairwise = beside(&V6_PAIRWISE, &kind).unwrap_or_default();
    let wpa2 = kind.starts_with("wpa2");
    cfg.set("ebtables.sys.status", "enabled");
    cfg.set("ebtables.sys.eap.status", "enabled");
    cfg.set("ebtables.sys.eap.1.status", "enabled");
    cfg.set("ebtables.sys.eap.1.devname", "ath0");
    let ssid = cfg_def(cfg, "wireless.1.ssid", "UBNT").to_owned();
    let auth = match text(st, "wpa_auth")? {
        "" => "WPA-PSK",
        auth => auth,
    };
    if ap {
        wpasupplicant_off(cfg);
        cfg.set("wireless.1.security.type", "none");
        cfg.set("aaa.status", "enabled");
        cfg.set("aaa.1.status", "enabled");
        cfg.set("aaa.1.wpa.mode", if wpa2 { "2" } else { "1" });
        cfg.set("aaa.1.wpa.1.pairwise", pairwise);
        cfg.set("aaa.1.driver", "madwifi");
        cfg.set("aaa.1.devname", "ath0");
        cfg.set("aaa.1.br.devname", "br0");
        cfg.set("aaa.1.ssid", &ssid);
        return wpa_ap(cfg, st, auth);
    }
    aaa_off(cfg);
    cfg.set("wireless.1.security.type", "none");
    cfg.set("wpasupplicant.status", "enabled");
    cfg.set("wpasupplicant.device.1.status", "enabled");
    cfg.set("wpasupplicant.device.1.devname", "ath0");
    cfg.set("wpasupplicant.device.1.driver", "madwifi");
    let proto = if wpa2 { "RSN" } else { "WPA" };
    put_profile(cfg, "proto.1.name", proto);
    put_profile(cfg, "pairwise.1.name", pairwise);
    put_profile(cfg, "ssid", &ssid);
    wpa_sta(cfg, st, auth)
}

fn put_profile(cfg: &mut Config, key: &str, value: &str) {
    cfg.set(&format!("{PROFILE}{key}"), value);
}

/// `set_wpa_ap()`.
fn wpa_ap(cfg: &mut Config, st: &State, auth: &str) -> Result<(), String> {
    cfg.set("aaa.1.wpa.key.1.mgmt", auth);
    if auth == "WPA-PSK" {
        let psk = text(st, "psk")?;
        cfg.set("aaa.1.radius.auth.1.status", "disabled");
        cfg.set("aaa.1.radius.acct.1.status", "disabled");
        cfg.set("aaa.1.wpa.psk", psk);
        put_profile(cfg, "psk", psk);
    } else {
        cfg.set("aaa.1.radius.auth.1.status", "enabled");
        put_server(cfg, st, "auth", "radius")?;
        let acct = yes(st, "acct_on")?;
        cfg.set("aaa.1.radius.acct.1.status", switch(acct));
        if acct {
            put_server(cfg, st, "acct", "acct")?;
        }
    }
    cfg.set("aaa.1.radius.macacl.status", "disabled");
    Ok(())
}

/// A RADIUS server: the section of the configuration, and what its fields start with in the state.
fn put_server(cfg: &mut Config, st: &State, section: &str, of: &str) -> Result<(), String> {
    let key = |name| format!("aaa.1.radius.{section}.1.{name}");
    cfg.set(&key("ip"), text(st, &format!("{of}_ip"))?);
    cfg.set(&key("port"), &str_of(st, &format!("{of}_port"))?);
    cfg.set(&key("secret"), text(st, &format!("{of}_secret"))?);
    Ok(())
}

/// `set_wpa_sta()`, with what the form sends: the fields of the other kind are disabled and do not
/// go.
fn wpa_sta(cfg: &mut Config, st: &State, auth: &str) -> Result<(), String> {
    let eap = auth != "WPA-PSK";
    let psk = if eap { "" } else { text(st, "psk")? };
    cfg.set("wpasupplicant.device.1.profile", auth);
    cfg.set("wpasupplicant.profile.1.name", auth);
    put_profile(cfg, "key_mgmt.1.name", auth);
    put_profile(cfg, "bssid", text(st, "ap_mac")?);
    if !psk.is_empty() {
        put_profile(cfg, "psk", psk);
        cfg.set("aaa.1.wpa.psk", psk);
    }
    let method = if eap { text(st, "eap_method")? } else { "" };
    put_profile(cfg, "eap.1.status", switch(!method.is_empty()));
    if !method.is_empty() {
        put_profile(cfg, "eap.1.name", method);
    }
    if eap {
        let user = text(st, "eap_user")?;
        if !user.is_empty() {
            put_profile(cfg, "identity", user);
        }
        put_profile(cfg, "anonymous_identity", text(st, "eap_anon")?);
        for (key, of) in [("password", "eap_pass"), ("phase2", "eap_inner")] {
            let value = text(st, of)?;
            if !value.is_empty() {
                put_profile(cfg, key, value);
            }
        }
    }
    Ok(())
}

/// `_v6_radius_macacl`, `set_radius_macacl()`: the RADIUS MAC authentication of an access point
/// without security (airos-tui keeps it as it is).
fn radius_macacl(cfg: &mut Config, st: &State) -> Result<(), String> {
    let on = yes(st, "radius_mac_on")?;
    let acct = on && yes(st, "acct_on")?;
    cfg.set("aaa.1.radius.macacl.status", switch(on));
    cfg.set("aaa.1.radius.auth.1.status", switch(on));
    cfg.set("aaa.1.radius.acct.1.status", switch(acct));
    if !on {
        cfg.set("aaa.status", "disabled");
        cfg.set("aaa.1.status", "disabled");
        return Ok(());
    }
    cfg.set("aaa.status", "enabled");
    cfg.set("aaa.1.devname", "ath0");
    let format = text(st, "radius_mac_format")?;
    cfg.set("aaa.1.radius.macacl.format", format);
    let pass = match text(st, "radius_mac_pass")? {
        "" => "enabled",
        pass => pass,
    };
    cfg.set("aaa.1.radius.macacl.password.status", pass);
    cfg.set("aaa.1.status", "enabled");
    cfg.set("aaa.1.wpa.mode", "0");
    put_server(cfg, st, "auth", "radius")?;
    if acct {
        put_server(cfg, st, "acct", "acct")?;
    }
    Ok(())
}

/// `_v6_save_advanced`: advanced.cgi, the parts airos-tui offers.
fn save_advanced(cfg: &mut Config, st: &State) -> Result<(), String> {
    let rts = match field(st, "rts")? {
        Value::Null => "off".to_owned(),
        rts => py::py_str(rts),
    };
    cfg.set("radio.1.rts", &rts);
    if !yes(st, "autoack_disabled")? {
        let ieee = cfg_def(cfg, "radio.1.ieee_mode", "").to_lowercase();
        put_ack(cfg, number(st, "distance")?, &ieee);
        cfg.set("radio.1.ack.auto", switch(yes(st, "ack_auto")?));
    }
    let aggregation = yes(st, "aggr_on")?;
    if aggregation {
        cfg.set(
            "radio.1.ampdu.frames",
            &number(st, "aggr_frames")?.to_string(),
        );
        cfg.set(
            "radio.1.ampdu.bytes",
            &number(st, "aggr_bytes")?.to_string(),
        );
    }
    cfg.set("radio.1.ampdu.status", switch(aggregation));
    cfg.set("netconf.2.allmulti", switch(yes(st, "mcast_data")?));
    let isolation = switch(yes(st, "isolation")?);
    cfg.set("wireless.1.l2_isolation", isolation);
    if !is_station(st)? {
        let enhance = if yes(st, "mcast_enh")? { "2" } else { "0" };
        cfg.set("wireless.1.mcast.enhance", enhance);
    }
    let sens = match field(st, "rx_sens")? {
        Value::Null => 0,
        _ => number(st, "rx_sens")?.saturating_add(96),
    };
    cfg.set("wireless.1.sens", &sens.to_string());
    Ok(())
}

/// `_v6_save_airmax`: ubnt.cgi (airMAX), whose checkbox exists only for access points, and the
/// priority only for stations.
fn save_airmax(cfg: &mut Config, st: &State) -> Result<(), String> {
    let station = is_station(st)?;
    let polling = !station && yes(st, "polling")?;
    cfg.set("radio.1.polling", switch(polling));
    if station {
        let priority = str_of(st, "sta_priority")?;
        if !priority.is_empty() {
            cfg.set("radio.1.pollingpri", &priority);
        }
    }
    Ok(())
}

/// `_v6_save_acl`: macacl.cgi, with the whole configuration back and the rules numbered from 1.
fn save_acl(cfg: &mut Config, st: &State) -> Result<(), String> {
    let old = cfg.keys().filter(|key| ACL_KEY_RE.is_match(key));
    let old: Vec<String> = old.map(str::to_owned).collect();
    for key in old {
        cfg.delete(&key);
    }
    let mut j = 0;
    for rule in rules(st)? {
        let mac = rule_text(rule, "mac")?;
        if MAC_RE.is_match(mac) {
            j += 1;
            let start = format!("wireless.1.mac_acl.{j}");
            cfg.set(&format!("{start}.status"), switch(yes(rule, "on")?));
            cfg.set(&format!("{start}.mac"), mac);
            let comment = rule_text(rule, "comment")?;
            cfg.set(&format!("{start}.comment"), comment);
        }
    }
    Ok(())
}
