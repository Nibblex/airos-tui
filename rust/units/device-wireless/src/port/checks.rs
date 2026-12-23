//! What each web would not let you save of the Wireless page, besides the power and the frequencies,
//! which `device-limits`' `check_config` checks.
//!
//! A message that the Python writes in pieces, one a line, is a `concat!` of the same pieces, so that
//! gate's `literals` finds them there.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use airos_tui_core_config::port::config::int;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_core_validation::port::validation::v_ssid;
use airos_tui_device_limits::port::limits::fmt_g;
use airos_tui_device_network::port::ipv4::address;
use serde_json::{Map, Value};

use super::radio::{v6_max_distance, width_number};
use super::tables::{MAC_RE, NO_ACK_DISTANCE, beside};
use super::text::{
    State, field, number, quotient, rule_text, rules, text, text_or_none, uesc, yes,
};

/// `_text_ok` of a value, or of nothing (`value or ""`: no range here takes an empty text): a text
/// with that many characters, all of them printable ASCII ones.
fn text_ok(value: &Value, length: RangeInclusive<usize>) -> bool {
    value.as_str().is_some_and(|text| {
        length.contains(&text.len()) && text.bytes().all(|b| (b' '..=b'~').contains(&b))
    })
}

/// `_v_eap`, its checks of an enterprise (EAP) profile, the main one (`eap`) or the backup SSID's
/// (`bk`): the user, the password and, if there is one, the anonymous identity.
fn v_eap(st: &State, profile: &str) -> Result<Vec<String>, String> {
    let of = |name| field(st, &format!("{profile}_{name}"));
    let (user, password, anon) = (of("user")?, of("pass")?, of("anon")?);
    let mut out = Vec::new();
    if !text_ok(user, 1..=63) {
        out.push(tr(
            "The user name must have between 1 and 63 printable ASCII characters.",
            &[],
        ));
    }
    if !text_ok(password, 1..=63) {
        out.push(tr(
            "The password must have between 1 and 63 printable ASCII characters.",
            &[],
        ));
    }
    if py::truthy(anon) && !text_ok(anon, 1..=63) {
        out.push(tr(
            concat!(
                "The anonymous identity must have between 1 and 63 printable ASCII ",
                "characters."
            ),
            &[],
        ));
    }
    Ok(out)
}

/// `_v_wpa_psk`, both webs: from 8 to 63 printable ASCII characters (a 64-digit hexadecimal key is
/// not accepted).
pub fn v_wpa_psk(value: &Value) -> Option<String> {
    let msgid = n_("The WPA key must have between 8 and 63 printable ASCII characters.");
    (!text_ok(value, 8..=63)).then(|| tr(msgid, &[]))
}

/// `_v_radius`: a server, `radius` or `acct`, with its name.
fn v_radius(st: &State, prefix: &str, label: &str) -> Result<Vec<String>, String> {
    let of = |name| field(st, &format!("{prefix}_{name}"));
    let server = [("server", Arg::Str(label))];
    let mut out = Vec::new();
    let ip = of("ip")?;
    if !py::truthy(ip) || address(&py::py_str(ip)).is_none() {
        let msgid = n_("{server}: the IP is not a valid IPv4 address.");
        out.push(tr(msgid, &server));
    }
    if !int(of("port")?)?.is_some_and(|port| (1..=65535).contains(&port)) {
        let msgid = n_("{server}: the port must be between 1 and 65535.");
        out.push(tr(msgid, &server));
    }
    if !text_ok(of("secret")?, 1..=32) {
        out.push(tr(
            concat!(
                "{server}: the secret must have between 1 and 32 printable ASCII ",
                "characters."
            ),
            &server,
        ));
    }
    Ok(out)
}

/// The message of a distance beyond the width's, in metres.
fn v_distance(width: &str, distance: i64, top: i64) -> Option<String> {
    let km = fmt_g(quotient(top.into(), 1000));
    let values = [("width", Arg::Str(width)), ("km", Arg::Num(km))];
    let msgid = n_("With {width} MHz the distance must be between 0 and {km} km.");
    (!(0..=top).contains(&distance)).then(|| tr(msgid, &values))
}

/// What the web would not let you save, besides the power and the frequencies.
pub fn wireless_errors(st: &State, board: &Map<String, Value>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let (v8, ap) = (*field(st, "flavor")? == "v8", yes(st, "ap")?);
    let ssid = text(st, "ssid")?;
    out.extend(if v8 {
        v_ssid(&uesc(ssid))
    } else {
        v_ssid(ssid)
    });
    let security = text(st, "security")?;
    let wpa = if v8 {
        security == "wpa2"
    } else {
        security.starts_with("wpa")
    };
    if wpa && *field(st, "wpa_auth")? == "WPA-PSK" {
        out.extend(v_wpa_psk(field(st, "psk")?));
    } else if wpa && ap {
        out.extend(v_radius(st, "radius", &tr("Authentication server", &[]))?);
        if yes(st, "acct_on")? {
            out.extend(v_radius(st, "acct", &tr("Accounting server", &[]))?);
        }
    } else if wpa {
        out.extend(v_eap(st, "eap")?);
    }
    let bad_mac = |mac: &str| !mac.is_empty() && !MAC_RE.is_match(mac);
    if !ap && bad_mac(text_or_none(st, "ap_mac")?) {
        out.push(tr("The AP MAC must be like 00:11:22:33:44:55.", &[]));
    }
    let rules = rules(st)?.into_iter();
    let macs = rules.map(|rule| Ok(rule_text(rule, "mac")?.to_uppercase()));
    let macs: Vec<String> = macs.collect::<Result<_, String>>()?;
    if macs.iter().any(|mac| !MAC_RE.is_match(mac)) {
        out.push(tr(
            "Every rule of the MAC ACL needs a MAC like 00:11:22:33:44:55.",
            &[],
        ));
    }
    if macs.iter().collect::<BTreeSet<_>>().len() != macs.len() {
        out.push(tr("The MAC ACL has the same MAC twice.", &[]));
    }
    if v8 {
        let chanbw = number(st, "chanbw")?;
        let top = beside(&NO_ACK_DISTANCE, &chanbw).unwrap_or(22500);
        // (with the automatic distance it is not used: its web's slider, which clamps it to the new
        // width's limit, does not stop a change of width there either)
        if !yes(st, "ack_auto")? {
            let width = width_number(chanbw);
            out.extend(v_distance(&width, number(st, "distance")?, top));
        }
        out.extend(v8_antenna(st)?);
        if !ap && yes(st, "bk_on")? {
            let backup = v8_backup(st)?;
            out.extend(backup);
        }
    } else if !yes(st, "ack_auto")? && !yes(st, "autoack_disabled")? {
        // (as on airOS 8: with the automatic distance, or airMAX without ACK, it is not used)
        let top = v6_max_distance(st, board)?;
        let distance = number(st, "distance")?;
        let width = number(st, "chanbw")?.to_string();
        out.extend(v_distance(&width, distance, top));
    }
    Ok(out)
}

/// airOS 8's antenna, with its gain and its cable's loss.
fn v8_antenna(st: &State) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let antenna = number(st, "antenna")?;
    if antenna == -1 {
        out.push(tr("Choose the antenna.", &[]));
    }
    if yes(st, "obey")? || antenna == 0 {
        let gain = number(st, "gain")?;
        if !(0..=40).contains(&gain) {
            let msgid = n_("The antenna gain must be a whole number from 0 to 40 dBi.");
            out.push(tr(msgid, &[]));
        } else if !(0..=gain).contains(&number(st, "loss")?) {
            let msgid = n_("The cable loss must be from 0 dB to the antenna gain.");
            out.push(tr(msgid, &[]));
        }
    }
    Ok(out)
}

/// The backup SSID of an airOS 8 station.
fn v8_backup(st: &State) -> Result<Vec<String>, String> {
    let mut errors = Vec::new();
    errors.extend(v_ssid(&uesc(text(st, "bk_ssid")?)));
    if *field(st, "bk_security")? == "wpa2" {
        if *field(st, "bk_wpa_auth")? == "WPA-PSK" {
            errors.extend(v_wpa_psk(field(st, "bk_psk")?));
        } else {
            errors.extend(v_eap(st, "bk")?); // (enterprise: as its main profile)
        }
    }
    let backup = |error: &String| tr("Backup SSID: {error}", &[("error", Arg::Str(error))]);
    let mut out: Vec<String> = errors.iter().map(backup).collect();
    let mac = text_or_none(st, "bk_mac")?;
    if !mac.is_empty() && !MAC_RE.is_match(mac) {
        out.push(tr(
            "Backup SSID: the AP MAC must be like 00:11:22:33:44:55.",
            &[],
        ));
    }
    Ok(out)
}
