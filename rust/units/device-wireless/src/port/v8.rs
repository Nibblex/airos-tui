//! airOS 8's Wireless page: its state, as the cfgMap of the web's WirelessBasic, WirelessSecurity,
//! Wireless_Advanced, WirelessBackupSsid and MacAclRule models reads it, and what saving it writes.

use airos_tui_core_config::port::config::{Config, cfg_def, freqs, indices, model_bool, on, v8_on};
use airos_tui_core_config::port::js::js_round;
use airos_tui_core_config::port::py;
use serde_json::{Map, Value, json};

use super::radio::{v8_antenna_id, v8_bands, v8_ieee_mode};
use super::tables::{ATPC_TARGET, CHANBW_AUTO_AP, LIGHT_HALF, V8_MIN_ACK, etsi};
use super::text::{
    State, board_number, but_two, cfg_number, field, join, list, number, quotient, rules, switch,
    uesc_value, yes,
};

/// The station's profiles: the main one and the backup SSID's.
const MAIN: &str = "wpasupplicant.profile.1.network.1.";
const BACKUP: &str = "wpasupplicant.profile.1.network.2.";

/// `cfg.get(key) or default`.
fn or<'a>(cfg: &'a Config, key: &str, default: &'a str) -> &'a str {
    cfg.get(key)
        .filter(|value| !value.is_empty())
        .unwrap_or(default)
}

/// `(cfg.get(key) or "enabled") == "enabled"`.
fn not_off(cfg: &Config, key: &str) -> bool {
    or(cfg, key, "enabled") == "enabled"
}

/// Whether the station's profile has a key: its kind, `NONE` for none.
fn station_wpa(cfg: &Config, kind: &str) -> bool {
    on(cfg, "wpasupplicant.status")
        && not_off(cfg, "wpasupplicant.device.1.status")
        && kind != "NONE"
}

fn security(wpa: bool) -> &'static str {
    if wpa { "wpa2" } else { "none" }
}

/// `_v8_wireless_state`.
pub fn state(cfg: &Config, board: &Map<String, Value>) -> Result<State, String> {
    let mut st = State::new();
    basic(cfg, board, &mut st)?;
    secured(cfg, &mut st)?;
    advanced(cfg, &mut st);
    backup(cfg, &mut st);
    Ok(st)
}

/// `state.update(fields)`: a field with its value each.
fn add<const N: usize>(st: &mut State, fields: [(&str, Value); N]) {
    st.extend(fields.map(|(field, value)| (field.to_owned(), value)));
}

/// WirelessBasic.
fn basic(cfg: &Config, board: &Map<String, Value>, st: &mut State) -> Result<(), String> {
    // `_v8_num`: a number, its default if there is none.
    let number = |key, default| cfg_number(cfg, key).unwrap_or(default);
    let flag = |key, default| model_bool(cfg, key, default);
    let (has_a, has_g) = v8_bands(board)?;
    let ieee = match or(cfg, "radio.1.ieee_mode", "auto") {
        "auto" if has_g && !has_a => "11nght",
        "auto" => "11acvht",
        mode => but_two(mode),
    };
    let country = cfg_number(cfg, "radio.countrycode").filter(|&cc| cc != 0);
    let own = board_number(board, "radio.1.ccode")?.filter(|&cc| cc != 0);
    let flex = number("radio.1.polling_ff_flex", 0);
    let duration = if flex == 0 {
        number("radio.1.polling_ff_dur", 0)
    } else {
        1
    };
    add(
        st,
        [
            (
                "ap",
                json!(or(cfg, "radio.1.mode", "managed").to_lowercase() == "master"),
            ),
            ("ptp", json!(flag("radio.1.ptpmode", true))),
            ("wds", json!(flag("wireless.1.wds.status", true))),
            (
                "ssid",
                json!(cfg_def(cfg, "wireless.1.ssid", "www.uisp.com")),
            ),
            ("ap_mac", json!(cfg.get(&format!("{MAIN}bssid")))),
            ("chanbw", json!(number("radio.1.chanbw", 0))),
            ("auto_chanbw", json!(flag("radio.1.scanbw.status", false))),
            ("gain", json!(number("radio.1.antenna.gain", 0))),
            ("loss", json!(number("radio.1.cable.loss", 2))),
            ("antenna", json!(v8_antenna_id(cfg, board, ieee)?)),
            ("power", json!(number("radio.1.txpower", 0))),
            ("freq", json!(number("radio.1.freq", 0))),
            ("center", json!(number("radio.1.center.1.freq", -1))),
            ("ieee", json!(ieee)),
            ("scan_on", json!(flag("radio.1.scan_list.status", false))),
            ("scan", json!(freqs(cfg.get("radio.1.scan_list.channels")))),
            ("obey", json!(flag("radio.1.reg_obey", true))),
            ("ack_auto", json!(flag("radio.1.ack.auto", false))),
            ("distance", json!(number("radio.1.ackdistance", 0))),
            ("country", json!(country.or(own).unwrap_or(840))),
            ("tdd_flex", json!(flex)),
            (
                "tdd_ratio",
                json!(number("radio.1.polling_ff_dl_ratio", 50)),
            ),
            (
                "ax_compat",
                json!(flag("radio.1.polling_11ax_compat", false)),
            ),
            // not in the web: the firmware reads it (iwpriv hide_ssid)
            ("hide_ssid", json!(on(cfg, "wireless.1.hide_ssid"))),
            ("tdd_duration", json!(duration)),
        ],
    );
    Ok(())
}

/// WirelessSecurity, with the rules of its MAC ACL.
fn secured(cfg: &Config, st: &mut State) -> Result<(), String> {
    let (own, station) = ("aaa.1.wpa.psk", format!("{MAIN}psk"));
    let main = |field: &str| json!(cfg.get(&format!("{MAIN}{field}")));
    let (wpa, auth, keys) = if yes(st, "ap")? {
        let wpa = on(cfg, "aaa.status")
            && not_off(cfg, "aaa.1.status")
            && cfg_number(cfg, "aaa.1.wpa.mode").is_some_and(|mode| mode > 0);
        let auth = or(cfg, "aaa.1.wpa.key.1.mgmt", "WPA-PSK");
        (wpa, auth, [own, &station])
    } else {
        let kind = format!("{MAIN}key_mgmt.1.name");
        let kind = or(cfg, &kind, "NONE");
        let auth = if kind == "NONE" { "WPA-PSK" } else { kind };
        (station_wpa(cfg, kind), auth, [&station, own])
    };
    let mut rules = Vec::new();
    for n in indices(cfg, "wireless.1.mac_acl")? {
        let rule = format!("wireless.1.mac_acl.{n}");
        rules.push(json!({
            "idx": n,
            "on": v8_on(cfg, &format!("{rule}.status")),
            "mac": cfg.get(&format!("{rule}.mac")),
            "comment": cfg.get(&format!("{rule}.comment")),
        }));
    }
    let port = |key, default| json!(cfg_number(cfg, key).unwrap_or(default));
    add(
        st,
        [
            ("security", json!(security(wpa))),
            ("wpa_auth", json!(auth)),
            ("psk", json!(or(cfg, keys[0], or(cfg, keys[1], "")))),
            ("radius_ip", json!(cfg.get("aaa.1.radius.auth.1.ip"))),
            ("radius_port", port("aaa.1.radius.auth.1.port", 1812)),
            (
                "radius_secret",
                json!(cfg.get("aaa.1.radius.auth.1.secret")),
            ),
            (
                "acct_on",
                json!(model_bool(cfg, "aaa.1.radius.acct.1.status", false)),
            ),
            ("acct_ip", json!(cfg.get("aaa.1.radius.acct.1.ip"))),
            ("acct_port", port("aaa.1.radius.acct.1.port", 1813)),
            ("acct_secret", json!(cfg.get("aaa.1.radius.acct.1.secret"))),
            ("eap_anon", main("anonymous_identity")),
            ("eap_user", main("identity")),
            ("eap_pass", main("password")),
            (
                "acl_on",
                json!(model_bool(cfg, "wireless.1.mac_acl.status", false)),
            ),
            (
                "acl_policy",
                json!(cfg_def(cfg, "wireless.1.mac_acl.policy", "allow")),
            ),
            ("acl_rules", json!(rules)),
            ("acl_rebuild", json!(false)),
            (
                "deauth",
                json!(cfg_number(cfg, "radio.1.polling_daprot") == Some(1)),
            ),
        ],
    );
    Ok(())
}

/// Wireless_Advanced.
fn advanced(cfg: &Config, st: &mut State) {
    let number = |key, default| cfg_number(cfg, key).unwrap_or(default);
    let flag = |key, default| json!(model_bool(cfg, key, default));
    let sens = number("radio.1.rx_sensitivity", -96);
    let rate = match or(cfg, "wireless.1.rate.mcs", "-1") {
        "0" => "2",
        rate => rate,
    };
    add(
        st,
        [
            ("ampdu", json!(number("wireless.1.ampdu.frames", 32))),
            ("sta_priority", json!(number("radio.1.pollingpri", 2))),
            ("isolation", flag("wireless.1.l2_isolation", false)),
            ("mcast_enh", json!(number("wireless.1.mcast.enhance", 1))),
            ("cmsbias", json!(number("radio.1.cmsbias", 0))),
            ("rx_sens_on", json!(sens > -96)),
            ("rx_sens", json!(sens)),
            ("atpc", flag("radio.1.atpc.status", false)),
            ("atpc_sta", flag("radio.1.atpc.sta.status", true)),
            (
                "atpc_target",
                json!(number("radio.1.atpc.threshold", ATPC_TARGET.1)),
            ),
            ("amsdu", json!(number("wireless.1.amsdu", 3))),
            ("rate", json!(rate)),
            ("rate_module", json!(number("radio.1.rc_mode", 0))),
            (
                "tdd_rese",
                json!(number("radio.1.polling_ff_sta_rx_rssi_th", 0) != 0),
            ),
            ("radar_change", json!(number("radio.1.radarmode", 0) == 1)),
        ],
    );
}

/// WirelessBackupSsid, the station's second profile.
fn backup(cfg: &Config, st: &mut State) {
    let key = |field: &str| format!("{BACKUP}{field}");
    let value = |field| cfg.get(&key(field));
    let kind = value("key_mgmt.1.name").filter(|kind| !kind.is_empty());
    let wpa = station_wpa(cfg, kind.unwrap_or("NONE"));
    add(
        st,
        [
            ("bk_security", json!(security(wpa))),
            ("bk_wpa_auth", json!(kind.unwrap_or("WPA-PSK"))),
            ("bk_psk", json!(value("psk").unwrap_or_default())),
            ("bk_anon", json!(value("anonymous_identity"))),
            ("bk_user", json!(value("identity"))),
            ("bk_pass", json!(value("password"))),
            ("bk_on", json!(model_bool(cfg, &key("status"), false))),
            ("bk_ssid", json!(value("ssid").unwrap_or_default())),
            ("bk_mac", json!(value("bssid").unwrap_or_default())),
        ],
    );
}

/// `_v8_put`, `setValue()` of the airOS 8 web: an empty, false or undefined value is not saved.
fn put(cfg: &mut Config, key: &str, value: impl Into<Value>) {
    let value = value.into();
    if value.is_null() || value == false || value == "" {
        cfg.delete(key);
    } else {
        cfg.set(key, &py::py_str(&value));
    }
}

/// Deletes the keys that start with one of `starts`.
fn delete_all(cfg: &mut Config, starts: &[&str]) {
    let gone = |key: &&str| starts.iter().any(|start| key.starts_with(start));
    let keys: Vec<String> = cfg.keys().filter(gone).map(str::to_owned).collect();
    for key in keys {
        cfg.delete(&key);
    }
}

/// `state["ap"]` and `state["ptp"]`, which most of the page depends on.
#[derive(Clone, Copy)]
struct Link {
    ap: bool,
    ptp: bool,
}

impl Link {
    /// Whether the page sets airMAX's frame: an access point in PtMP.
    fn tdd(self) -> bool {
        self.ap && !self.ptp
    }
}

/// `_v8_wireless_save`: what saving the whole page writes.
pub fn save(cfg: &mut Config, st: &State, board: &Map<String, Value>) -> Result<(), String> {
    let (ap, ptp) = (yes(st, "ap")?, yes(st, "ptp")?);
    let link = Link { ap, ptp };
    let ssid = uesc_value(field(st, "ssid")?);
    if st.get("acl_rebuild").is_some_and(py::truthy) {
        // the MAC ACL dialog: removeSections("wireless.1.mac_acl")
        delete_all(cfg, &["wireless.1.mac_acl."]);
    }
    save_basic(cfg, st, board, link, &ssid)?;
    save_security(cfg, st, ap, &ssid)?;
    save_advanced(cfg, st, link)?;
    save_backup(cfg, st, ap)?;
    ebtables(cfg, st)
}

/// WirelessBasic.
fn save_basic(
    cfg: &mut Config,
    st: &State,
    board: &Map<String, Value>,
    link: Link,
    ssid: &Value,
) -> Result<(), String> {
    let (ap, ptp, tdd) = (link.ap, link.ptp, link.tdd());
    put(cfg, "wireless.1.ssid", ssid.clone());
    put(cfg, &format!("{MAIN}ssid"), ssid.clone());
    let wds = ptp || yes(st, "wds")?;
    put(cfg, "wireless.1.wds.status", switch(wds));
    put(cfg, &format!("{MAIN}bssid"), field(st, "ap_mac")?.clone());
    let chanbw = number(st, "chanbw")?;
    if chanbw != CHANBW_AUTO_AP {
        put(cfg, "radio.1.chanbw", chanbw);
    }
    let auto = !ap && yes(st, "auto_chanbw")?;
    put(cfg, "radio.1.scanbw.status", switch(auto));
    put(cfg, "radio.1.antenna.gain", number(st, "gain")?);
    put(cfg, "radio.1.cable.loss", number(st, "loss")?);
    if board_number(board, "radio.1.antennas")?.is_some_and(|count| count > 0) {
        put(cfg, "radio.1.antenna.id", number(st, "antenna")?);
    }
    put(cfg, "radio.1.txpower", number(st, "power")?);
    let center = number(st, "center")?;
    let freq = if center == 0 { 0 } else { number(st, "freq")? };
    put(cfg, "radio.1.freq", freq);
    let center = if center == -1 { 0 } else { center };
    put(cfg, "radio.1.center.1.freq", center);
    put(cfg, "radio.1.mode", if ap { "master" } else { "managed" });
    put(cfg, "radio.1.ptpmode", bit(ptp));
    if ap {
        let compat = !(ptp || chanbw == 30);
        put(cfg, "radio.1.polling_11ac_11n_compat", bit(compat));
    }
    put(cfg, "radio.1.ieee_mode", v8_ieee_mode(st, board)?);
    let scan = yes(st, "scan_on")? && !auto;
    put(cfg, "radio.1.scan_list.status", switch(scan));
    let scan = join(list(st, "scan")?);
    put(cfg, "radio.1.scan_list.channels", scan);
    put(cfg, "radio.1.reg_obey", switch(yes(st, "obey")?));
    put(cfg, "radio.1.ack.auto", switch(yes(st, "ack_auto")?));
    let distance = number(st, "distance")?;
    put(cfg, "radio.1.ackdistance", distance);
    let ack = V8_MIN_ACK as f64 + quotient(distance.into(), LIGHT_HALF);
    put(cfg, "radio.1.acktimeout", js_round(ack)?);
    let country = number(st, "country")?;
    put(cfg, "radio.countrycode", country);
    put(cfg, "radio.1.countrycode", country);
    let flex = if tdd { number(st, "tdd_flex")? } else { 0 };
    put(cfg, "radio.1.polling_ff_flex", flex);
    let (duration, ratio) = if tdd {
        (number(st, "tdd_duration")?, number(st, "tdd_ratio")?)
    } else {
        (0, 50)
    };
    let fixed = if duration == 1 { 0 } else { duration };
    put(cfg, "radio.1.polling_ff_dur", fixed);
    put(cfg, "radio.1.polling_ff_dl_ratio", ratio);
    if cfg.contains("radio.1.polling_11ax_compat") {
        // only AX-capable devices have it
        let can = tdd && [20, 40].contains(&chanbw) && duration != 0;
        let compat = if can {
            switch(yes(st, "ax_compat")?).into()
        } else {
            Value::Null
        };
        put(cfg, "radio.1.polling_11ax_compat", compat);
    }
    let hide = yes(st, "hide_ssid")?;
    put(cfg, "wireless.1.hide_ssid", switch(hide));
    Ok(())
}

fn bit(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// Each key with its value.
fn put_all<const N: usize>(cfg: &mut Config, start: &str, values: [(&str, &str); N]) {
    for (key, value) in values {
        put(cfg, &format!("{start}{key}"), value);
    }
}

/// The enterprise (EAP) keys that a profile of the station has besides its user's.
const EAP: [(&str, &str); 3] = [
    ("eap.1.status", "enabled"),
    ("eap.1.name", "TTLS PEAP"),
    ("phase2", "auth=MSCHAPV2"),
];

/// WirelessSecurity, with the rules of its MAC ACL.
fn save_security(cfg: &mut Config, st: &State, ap: bool, ssid: &Value) -> Result<(), String> {
    let own = |key: &str| field(st, key).cloned();
    let (auth, psk) = (own("wpa_auth")?, own("psk")?);
    let wpa = field(st, "security")? != "none";
    // (accounting goes with a RADIUS server: an access point with a shared key turns it off)
    let shared = wpa && auth == "WPA-PSK";
    if ap && wpa {
        let keys = [
            ("status", "enabled"),
            ("1.status", "enabled"),
            ("1.wpa.mode", "2"),
            ("1.wpa.1.pairwise", "CCMP"),
            ("1.devname", "ath0"),
        ];
        put_all(cfg, "aaa.", keys);
        put(cfg, "aaa.1.ssid", ssid.clone());
        put(cfg, "aaa.1.wpa.key.1.mgmt", auth.clone());
        // (its servers: below, as their fields keep them)
        put(cfg, "aaa.1.radius.auth.1.status", switch(!shared));
        if shared {
            put(cfg, "aaa.1.radius.acct.1.status", "disabled");
            put(cfg, "aaa.1.wpa.psk", psk.clone());
            put(cfg, &format!("{MAIN}psk"), psk);
        }
    } else {
        put_all(
            cfg,
            "aaa.",
            [("status", "disabled"), ("1.status", "disabled")],
        );
        if !ap {
            save_station(cfg, st, wpa.then_some((auth, psk)), ssid)?;
        }
    }
    if ap {
        let off = [("device.1.status", "disabled"), ("status", "disabled")];
        put_all(cfg, "wpasupplicant.", off);
    }
    put(cfg, "aaa.1.radius.auth.1.ip", own("radius_ip")?);
    put(cfg, "aaa.1.radius.auth.1.port", number(st, "radius_port")?);
    put(cfg, "aaa.1.radius.auth.1.secret", own("radius_secret")?);
    let acct = yes(st, "acct_on")? && !(ap && shared);
    put(cfg, "aaa.1.radius.acct.1.status", switch(acct));
    put(cfg, "aaa.1.radius.acct.1.ip", own("acct_ip")?);
    put(cfg, "aaa.1.radius.acct.1.port", number(st, "acct_port")?);
    put(cfg, "aaa.1.radius.acct.1.secret", own("acct_secret")?);
    for (key, name) in USER {
        put(cfg, &format!("{MAIN}{key}"), own(&format!("eap_{name}"))?);
    }
    let acl = ap && yes(st, "acl_on")?;
    put(cfg, "wireless.1.mac_acl.status", switch(acl));
    put(cfg, "wireless.1.mac_acl.policy", own("acl_policy")?);
    let deauth = ap && yes(st, "deauth")?;
    let deauth = if deauth { "1".into() } else { Value::Null };
    put(cfg, "radio.1.polling_daprot", deauth);
    for rule in rules(st)? {
        // MacAclRule models
        let start = format!("wireless.1.mac_acl.{}.", py::py_str(field(rule, "idx")?));
        put(cfg, &format!("{start}status"), switch(yes(rule, "on")?));
        for key in ["mac", "comment"] {
            put(cfg, &format!("{start}{key}"), field(rule, key)?.clone());
        }
    }
    Ok(())
}

/// The user of an enterprise profile: each key, and what follows the profile's `eap_` or `bk_` in
/// the state.
const USER: [(&str, &str); 3] = [
    ("anonymous_identity", "anon"),
    ("identity", "user"),
    ("password", "pass"),
];

/// The station's main profile, with the kind of its key and the shared one if it has a key.
fn save_station(
    cfg: &mut Config,
    st: &State,
    wpa: Option<(Value, Value)>,
    ssid: &Value,
) -> Result<(), String> {
    let keys = [
        ("status", "enabled"),
        ("device.1.status", "enabled"),
        ("device.1.profile", "AUTO"),
        ("device.1.devname", "ath0"),
        ("profile.1.name", "AUTO"),
    ];
    let mac = field(st, "ap_mac")?;
    put_all(cfg, "wpasupplicant.", keys);
    put(cfg, &format!("{MAIN}ssid"), ssid.clone());
    put(cfg, &format!("{MAIN}priority"), "100");
    put(cfg, &format!("{MAIN}bssid"), mac.clone());
    let Some((auth, psk)) = wpa else {
        put(cfg, &format!("{MAIN}key_mgmt.1.name"), "NONE");
        return Ok(());
    };
    put_all(
        cfg,
        MAIN,
        [("pairwise.1.name", "CCMP"), ("proto.1.name", "RSN")],
    );
    put(cfg, &format!("{MAIN}key_mgmt.1.name"), auth.clone());
    if auth == "WPA-PSK" {
        put(cfg, &format!("{MAIN}psk"), psk.clone());
        put(cfg, "aaa.1.wpa.psk", psk);
    }
    if auth == "WPA-EAP" {
        put_all(cfg, MAIN, EAP);
        for (key, name) in USER {
            let value = field(st, &format!("eap_{name}"))?;
            put(cfg, &format!("{MAIN}{key}"), value.clone());
        }
    } else {
        put(cfg, &format!("{MAIN}eap.1.status"), "disabled");
    }
    Ok(())
}

/// Wireless_Advanced.
fn save_advanced(cfg: &mut Config, st: &State, link: Link) -> Result<(), String> {
    let (ap, tdd) = (link.ap, link.tdd());
    // `value if on else other`: only the one it takes is read
    let either = |on: bool, key: &str, other: i64| if on { number(st, key) } else { Ok(other) };
    let legacy = tdd && number(st, "tdd_duration")? <= 0;
    put(cfg, "radio.1.cmsbias", either(legacy, "cmsbias", 0)?);
    put(cfg, "wireless.1.ampdu.frames", number(st, "ampdu")?);
    put(cfg, "wireless.1.ampdu.status", "enabled");
    put(cfg, "radio.1.pollingpri", number(st, "sta_priority")?);
    let isolation = yes(st, "isolation")?;
    put(cfg, "wireless.1.l2_isolation", switch(isolation));
    put(
        cfg,
        "wireless.1.mcast.enhance",
        either(tdd, "mcast_enh", 0)?,
    );
    let sens = either(yes(st, "rx_sens_on")?, "rx_sens", -96)?;
    put(cfg, "radio.1.rx_sensitivity", sens);
    let atpc = ap && yes(st, "atpc")?;
    put(cfg, "radio.1.atpc.status", switch(atpc));
    put(cfg, "radio.1.atpc.sta.status", switch(yes(st, "atpc_sta")?));
    put(cfg, "radio.1.atpc.threshold", number(st, "atpc_target")?);
    put(cfg, "wireless.1.amsdu", number(st, "amsdu")?);
    put(cfg, "wireless.1.rate.mcs", field(st, "rate")?.clone());
    put(cfg, "wireless.1.rate.auto", "enabled");
    put(cfg, "radio.1.rc_mode", number(st, "rate_module")?);
    let rese = tdd && yes(st, "tdd_rese")?;
    put(cfg, "radio.1.polling_ff_sta_rx_rssi_th", bit(rese));
    if tdd && etsi(number(st, "country")?) {
        put(cfg, "radio.1.radarmode", bit(yes(st, "radar_change")?));
    }
    Ok(())
}

/// WirelessBackupSsid.
fn save_backup(cfg: &mut Config, st: &State, ap: bool) -> Result<(), String> {
    let own = |key: &str| field(st, key).cloned();
    let key = |name: &str| format!("{BACKUP}{name}");
    put(cfg, &key("priority"), 2);
    if own("bk_security")? == "wpa2" {
        put_all(
            cfg,
            BACKUP,
            [("proto.1.name", "RSN"), ("pairwise.1.name", "CCMP")],
        );
        let auth = own("bk_wpa_auth")?;
        put(cfg, &key("key_mgmt.1.name"), auth.clone());
        if auth == "WPA-PSK" {
            put(cfg, &key("psk"), own("bk_psk")?);
        }
        if auth == "WPA-EAP" {
            put_all(cfg, BACKUP, EAP);
        } else {
            put(cfg, &key("eap.1.status"), "disabled");
        }
    } else {
        put(cfg, &key("key_mgmt.1.name"), "NONE");
        for name in ["psk", "pairwise.1.name", "proto.1.name"] {
            cfg.delete(&key(name));
        }
    }
    for (name, of) in USER {
        put(cfg, &key(name), own(&format!("bk_{of}"))?);
    }
    let on = yes(st, "bk_on")?;
    put(cfg, &key("status"), switch(on));
    if on && !ap {
        let keys = [
            ("status", "enabled"),
            ("device.1.devname", "ath0"),
            ("device.1.status", "enabled"),
        ];
        put_all(cfg, "wpasupplicant.", keys);
    }
    put(cfg, &key("ssid"), uesc_value(field(st, "bk_ssid")?));
    put(cfg, &key("bssid"), uesc_value(field(st, "bk_mac")?));
    Ok(())
}

/// `_v8_ebtables`, the network helper on every save: the bridge's ARP-NAT (station without WDS) and
/// EAPOL (WPA, or WPA in the backup profile) entries, rebuilt.
fn ebtables(cfg: &mut Config, st: &State) -> Result<(), String> {
    delete_all(cfg, &["ebtables.sys.arpnat.", "ebtables.sys.eap."]);
    let mut wireless = Vec::new();
    for b in indices(cfg, "bridge")? {
        if or(cfg, &format!("bridge.{b}.devname"), "").is_empty() {
            continue;
        }
        for p in indices(cfg, &format!("bridge.{b}.port"))? {
            let port = or(cfg, &format!("bridge.{b}.port.{p}.devname"), "");
            if port.starts_with("ath") || port.starts_with("wlan") {
                wireless.push(port.to_owned());
            }
        }
    }
    let wpa = field(st, "security")? == "wpa2" || field(st, "bk_security")? == "wpa2";
    let arpnat = !yes(st, "ap")? && !yes(st, "wds")?;
    let mut whole = wireless.clone();
    whole.retain(|port| !port.contains('.'));
    for (name, wanted, ports) in [("arpnat", arpnat, wireless), ("eap", wpa, whole)] {
        if wanted && !ports.is_empty() {
            let section = format!("ebtables.sys.{name}");
            for section in ["ebtables", "ebtables.sys", &section] {
                cfg.set(&format!("{section}.status"), "enabled");
            }
            for (j, port) in (1..).zip(&ports) {
                cfg.set(&format!("{section}.{j}.status"), "enabled");
                cfg.set(&format!("{section}.{j}.devname"), port);
            }
        }
    }
    Ok(())
}
