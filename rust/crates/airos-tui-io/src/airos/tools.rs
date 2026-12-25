//! The web's tools: what the antenna measures, hears and asks by itself. Each method asks once, as
//! its page does each time.

use std::time::Duration;

use airos_tui_core_config::port::js::{js_parse_float, js_parse_int};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_client::port::client::short;
use serde_json::{Map, Value, json};

use super::{AirOS, Call, answered};
use crate::error::Error;
use crate::form::urlencode;
use crate::http::Answer;
use crate::page::{dict, json_of, object_of};

/// The characters of a body that an error shows.
const SHORT: i64 = 160;

/// An error's body.
fn said(answer: &Answer) -> String {
    short(&answer.body, SHORT)
}

/// The object that a page answers with a 200, or the error that names it.
fn object_from(path: &str, answer: &Answer) -> Result<Map<String, Value>, Error> {
    let found = object_of(answer)?.filter(|_| answer.status == 200);
    found.ok_or_else(|| answered(path, answer, &said(answer)))
}

impl AirOS {
    /// `airview_data`: airOS 8: one read of the spectrum, as its airView dialog when it has no
    /// WebSocket. With the management radio on, the antenna answers it empty.
    pub fn airview_data(&self) -> Result<Map<String, Value>, Error> {
        let answer = self.request(&Call {
            timeout: Some(Duration::from_secs(10)),
            ..Call::get("/airviewdata.cgi")
        })?;
        let found = object_of(&answer)?.filter(|_| answer.status == 200);
        found.ok_or_else(|| {
            let body = Some(said(&answer)).filter(|body| !body.is_empty());
            let body = body.unwrap_or_else(|| tr("(empty)", &[]));
            answered("airviewdata.cgi", &answer, &body)
        })
    }

    /// `site_survey`: airOS 8: one read of the access points around. `again` keeps the results of the
    /// scan that goes on, which its `scan_status` tells.
    pub fn site_survey(&self, again: bool) -> Result<Map<String, Value>, Error> {
        if !self.is_v8() {
            return Err(Error::AirOS(tr(
                "On airOS 6 the site survey is in the device's web (Tools).",
                &[],
            )));
        }
        let update = if again { "last" } else { "" };
        let query = urlencode(&[("iface", "ath0"), ("update", update)]);
        let answer = self.request(&Call {
            timeout: Some(Duration::from_secs(15)),
            ..Call::get(&format!("/survey.json.cgi?{query}"))
        })?;
        object_from("survey.json.cgi", &answer)
    }

    /// `device_discovery`: airOS 8: the antenna asks on its networks with Ubiquiti discovery, for that
    /// long, and answers what it found. As its web, an answer that is no JSON is read again without
    /// what is not printable ASCII.
    pub fn device_discovery(&self, duration_ms: u32) -> Result<Vec<Map<String, Value>>, Error> {
        let form = urlencode(&[
            ("discover", "y"),
            ("duration", &duration_ms.to_string()),
            ("filter_aircube", ""),
        ]);
        let duration = Duration::from_millis(duration_ms.into());
        let answer = self.request(&Call {
            timeout: Some(duration + Duration::from_secs(5)),
            ..Call::form("/discovery.cgi", form.as_bytes())
        })?;
        let mut found = json_of(&answer.body)?;
        if found.is_none() {
            let body = answer.body.iter().copied();
            let printable: Vec<u8> = body.filter(|b| (b' '..=b'~').contains(b)).collect();
            found = json_of(&printable)?;
        }
        // (whatever its status)
        let mut found = found
            .and_then(dict)
            .ok_or_else(|| answered("discovery.cgi", &answer, &said(&answer)))?;
        let Some(Value::Array(devices)) = found.get_mut("devices").map(Value::take) else {
            return Ok(Vec::new());
        };
        Ok(devices.into_iter().filter_map(dict).collect())
    }

    /// `ip_scan`: the addresses that airOS 8's web offers as destinations.
    pub fn ip_scan(&self) -> Result<Vec<String>, Error> {
        let answer = self.request(&Call::get("/ipscan.cgi"))?;
        if answer.status != 200 {
            return Err(answered("ipscan.cgi", &answer, &said(&answer)));
        }
        let text = String::from_utf8_lossy(&answer.body);
        let lines = text.split('\n').map(py::py_strip);
        let lines = lines.filter(|line| !line.is_empty());
        Ok(lines.map(str::to_owned).collect())
    }

    /// `ping_once`: airOS 8: one ping from the antenna, as `device-tools`' `ping_stats` reads it:
    /// `host`, `time` (ms) and `ttl`, or `host`, `timeout` and whether it is another `error`.
    pub fn ping_once(&self, ip: &str, size: i64) -> Result<Map<String, Value>, Error> {
        let form = urlencode(&[("ip_addr", ip), ("ping_size", &size.to_string())]);
        let answer = self.request(&Call {
            timeout: Some(Duration::from_secs(20)),
            ..Call::form("/pingtest_action.cgi", form.as_bytes())
        })?;
        let text = String::from_utf8_lossy(&answer.body);
        let text = py::py_strip(&text);
        if answer.status != 200 || text.is_empty() {
            return Err(answered("pingtest_action.cgi", &answer, &said(&answer)));
        }
        // (code|host|time|ttl)
        let parts: Vec<&str> = text.split('|').collect();
        let number = |part| js_parse_int(part).map_err(|error| Error::from_unit(&error));
        let code = number(parts[0])?;
        let result = match parts.as_slice() {
            [_, host, time, ttl, ..] if code == Some(0) => {
                json!({"host": host, "time": milliseconds(time), "ttl": number(ttl)?})
            }
            _ => json!({"host": ip, "timeout": true, "error": code != Some(-4)}),
        };
        Ok(dict(result).unwrap_or_default())
    }

    /// `traceroute_hop`: airOS 8: one hop of a route, with its name if `resolve`.
    pub fn traceroute_hop(
        &self,
        target: &str,
        hop: i64,
        resolve: bool,
    ) -> Result<Map<String, Value>, Error> {
        let form = urlencode(&[
            ("target", target),
            ("hop", &hop.to_string()),
            ("resolve", if resolve { "yes" } else { "" }),
        ]);
        let answer = self.request(&Call {
            timeout: Some(Duration::from_secs(30)),
            ..Call::form("/api/traceroute", form.as_bytes())
        })?;
        object_from("api/traceroute", &answer)
    }

    /// `speed_test`: airOS 8: its Speed Test, as its web without the WebSocket: `action` is `remote`,
    /// `start`, `status` or `stop`. The fields have the other device's password: an error names the
    /// page without them, and shows what the antenna answered.
    pub fn speed_test(&self, fields: &[(&str, &str)]) -> Result<Map<String, Value>, Error> {
        let answer = self.request(&Call {
            timeout: Some(Duration::from_secs(15)),
            ..Call::get(&format!("/sptest_action.cgi?{}", urlencode(fields)))
        })?;
        object_from("sptest_action.cgi", &answer)
    }
}

/// `js_parse_float(text) or 0.0`, with the bridge's marker for what JSON does not write.
fn milliseconds(text: &str) -> Value {
    match js_parse_float(text) {
        Some(f64::INFINITY) => json!({"$num": "Infinity"}),
        Some(f64::NEG_INFINITY) => json!({"$num": "-Infinity"}),
        Some(time) if time != 0.0 => time.into(),
        _ => 0.0.into(),
    }
}
