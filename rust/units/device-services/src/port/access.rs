//! The rest of its Services page (airOS 8): SNMP, the web server, SSH, Telnet and the system log.
//!
//! As its models read them: a missing key keeps the model's default (SSH and the system log on, SNMP
//! and Telnet off, HTTPS on port 443, HTTP on 80); on saving, a section writes all its fields (an
//! empty value is left out). Gen3 boards have no SNMP or Telnet there.

use airos_tui_core_config::port::config::{Config, Updates, WEB_IPV4_RE, gen3, model_bool};
use airos_tui_core_config::port::js::{js_parse_int, port_kind};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{n_, tr};
use airos_tui_device_limits::port::limits::SYSTEM_PORTS;
use serde_json::{Value, json};

use super::value::{Fields, item, saved, saved_or_none, switch, typed, updates};
use super::watchdog::{between, whole};

/// A port's range.
const PORTS: (i64, i64) = (1, 65535);

/// Its portSys messages: required, range, invalid range, the system's, another's.
const PORT_MESSAGES: [&str; 5] = [
    n_("Server Port is required"),
    n_("Server Port must be between {low} and {high}"),
    n_("Server Port is invalid"),
    n_("Server Port is used by system"),
    n_("Server Port is used by another service"),
];
const HTTPS_PORT_MESSAGES: [&str; 5] = [
    n_("Secure Server Port is required"),
    n_("Secure Server Port must be between {low} and {high}"),
    n_("Secure Server Port is invalid"),
    n_("Secure Server Port is used by system"),
    n_("Secure Server Port is used by another service"),
];

/// `_model_port`.
fn model_port(cfg: &Config, key: &str, default: i64) -> Result<String, String> {
    let port = cfg.get(key).map_or(Ok(None), js_parse_int)?;
    Ok(port.unwrap_or(default).to_string())
}

/// Which of them its web's Services page has: all on airOS 8 but SNMP and Telnet on Gen3 boards; none
/// of them here for airOS 6 (another web).
pub fn access_offered(flavor: Option<&str>, board: &Fields) -> Result<Value, String> {
    let v8 = flavor == Some("v8");
    let not_gen3 = v8 && !gen3(board)?;
    Ok(json!({"snmp": not_gen3, "web": v8, "ssh": v8, "telnet": not_gen3, "syslog": v8}))
}

pub fn snmp_settings(cfg: &Config) -> Value {
    let text = |key| cfg.get(key).unwrap_or_default();
    json!({
        "on": model_bool(cfg, "snmp.status", false),
        "community": cfg.get("snmp.community").unwrap_or("public"),
        "contact": text("snmp.contact"),
        "location": text("snmp.location"),
    })
}

/// Its rules while the agent is on: the three fields required.
pub fn snmp_problem(field: &str, value: &Value) -> Option<String> {
    let required = match field {
        "community" => n_("SNMP Community is required"),
        "contact" => n_("SNMP Contact is required"),
        "location" => n_("SNMP Location is required"),
        _ => return None,
    };
    typed(value).is_empty().then(|| tr(required, &[]))
}

pub fn plan_snmp(s: &Fields) -> Result<Updates, String> {
    Ok(updates([
        ("snmp.status", switch(s, "on")?),
        ("snmp.community", saved_or_none(s, "community")?),
        ("snmp.contact", saved_or_none(s, "contact")?),
        ("snmp.location", saved_or_none(s, "location")?),
    ]))
}

/// Its web server: HTTPS on or off and both ports (its session timeout is kept: the page does not
/// show it).
pub fn web_settings(cfg: &Config) -> Result<Value, String> {
    Ok(json!({
        "https": model_bool(cfg, "httpd.https.status", true),
        "https_port": model_port(cfg, "httpd.https.port", 443)?,
        "http_port": model_port(cfg, "httpd.port", 80)?,
    }))
}

pub fn plan_web(ws: &Fields) -> Result<Updates, String> {
    Ok(updates([
        ("httpd.status", Some("enabled".to_owned())),
        ("httpd.https.status", switch(ws, "https")?),
        ("httpd.https.port", saved(ws, "https_port")?),
        ("httpd.port", saved(ws, "http_port")?),
    ]))
}

/// Where its web answers with these settings: over HTTPS on its port while it is on (the HTTP port
/// sends there), over HTTP otherwise.
pub fn web_endpoint(ws: &Fields) -> Result<(&'static str, i64), String> {
    let (scheme, port) = if py::truthy(item(ws, "https")?) {
        ("https", "https_port")
    } else {
        ("http", "http_port")
    };
    Ok((scheme, py::py_int_of(item(ws, port)?)?))
}

pub fn ssh_settings(cfg: &Config) -> Result<Value, String> {
    Ok(json!({
        "on": model_bool(cfg, "sshd.status", true),
        "port": model_port(cfg, "sshd.port", 22)?,
        "passwd": model_bool(cfg, "sshd.auth.passwd", true),
    }))
}

pub fn plan_ssh(s: &Fields) -> Result<Updates, String> {
    Ok(updates([
        ("sshd.status", switch(s, "on")?),
        ("sshd.port", saved(s, "port")?),
        ("sshd.auth.passwd", switch(s, "passwd")?),
    ]))
}

pub fn telnet_settings(cfg: &Config) -> Result<Value, String> {
    Ok(json!({
        "on": model_bool(cfg, "telnetd.status", false),
        "port": model_port(cfg, "telnetd.port", 23)?,
    }))
}

pub fn plan_telnet(s: &Fields) -> Result<Updates, String> {
    Ok(updates([
        ("telnetd.status", switch(s, "on")?),
        ("telnetd.port", saved(s, "port")?),
    ]))
}

pub fn syslog_settings(cfg: &Config) -> Result<Value, String> {
    Ok(json!({
        "on": model_bool(cfg, "syslog.status", true),
        "remote": model_bool(cfg, "syslog.remote.status", false),
        "ip": cfg.get("syslog.remote.ip").unwrap_or_default(),
        "port": model_port(cfg, "syslog.remote.port", 514)?,
    }))
}

/// Its rules while the remote log is on (its label for the IP ends in a colon, which its messages
/// carry: here without it).
pub fn syslog_problem(field: &str, value: &Value) -> Result<Option<String>, String> {
    let text = typed(value);
    let problem = match field {
        "ip" if text.is_empty() => tr("Remote Log IP Address is required", &[]),
        "ip" if WEB_IPV4_RE.is_match(&text) => return Ok(None),
        "ip" => tr("Remote Log IP Address is invalid", &[]),
        _ if text.is_empty() => tr("Remote Log Port is required", &[]),
        _ if whole(&text, PORTS)? => return Ok(None),
        _ => between(
            n_("Remote Log Port must be between {low} and {high}"),
            PORTS,
        ),
    };
    Ok(Some(problem))
}

pub fn plan_syslog(s: &Fields) -> Result<Updates, String> {
    Ok(updates([
        ("syslog.status", switch(s, "on")?),
        ("syslog.remote.status", switch(s, "remote")?),
        ("syslog.remote.ip", saved_or_none(s, "ip")?),
        ("syslog.remote.port", saved(s, "port")?),
    ]))
}

/// A server's port as it is saved: the number its web reads (`parseInt`), so that "0x16" or "+22",
/// which its check lets through, do not reach the device as such. `None` for a text that starts with
/// no number.
pub fn service_port(text: &str) -> Result<Option<i64>, String> {
    js_parse_int(py::py_strip(text))
}

/// Its required and portSys for a server's port (`service`: web, ssh or telnet; `field`: http_port,
/// https_port or port; `cfg` with the other services as they will be): a port, not one the system
/// keeps, nor one another server already uses (a range a:b, which its check takes, is not one here).
pub fn service_port_problem(
    service: &str,
    field: &str,
    value: &Value,
    cfg: &Config,
) -> Result<Option<String>, String> {
    let [required, out_of_range, invalid, system, other] = if field == "https_port" {
        HTTPS_PORT_MESSAGES
    } else {
        PORT_MESSAGES
    };
    let text = typed(value);
    if text.is_empty() {
        return Ok(Some(tr(required, &[])));
    }
    // (its check takes a:b too, which would leave the server down)
    let kind = if text.contains(':') {
        Some("invalid")
    } else {
        port_kind(&text)?
    };
    match kind {
        Some("invalid") => return Ok(Some(tr(invalid, &[]))),
        Some(_) => return Ok(Some(between(out_of_range, PORTS))),
        None => {}
    }
    let n = js_parse_int(&text)?;
    if SYSTEM_PORTS.iter().any(|(port, _)| Some(*port) == n) {
        return Ok(Some(tr(system, &[])));
    }
    let (web, ssh, telnet) = (
        web_settings(cfg)?,
        ssh_settings(cfg)?,
        telnet_settings(cfg)?,
    );
    let used = [
        (field != "http_port", &web["http_port"]),
        (
            field != "https_port" && web["https"] == true,
            &web["https_port"],
        ),
        (service != "ssh" && ssh["on"] == true, &ssh["port"]),
        (service != "telnet" && telnet["on"] == true, &telnet["port"]),
    ];
    let n = n.map(|n| n.to_string());
    let taken = (used.iter()).any(|(used, port)| *used && port.as_str() == n.as_deref());
    Ok(taken.then(|| tr(other, &[])))
}
