//! The airOS 8 web's Network Ping and Traceroute: their rules, figures and tables.

use airos_tui_core_config::port::config::{WEB_IPV4_RE, web_ipv6_ok};
use airos_tui_core_config::port::js::{js_round, js_str};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use serde_json::{Map, Value, json};

use super::value::{each, get, item, number, some, text, typed, whole_number};

/// Its defaults.
pub const PING_COUNT: i64 = 5;
pub const PING_SIZE: i64 = 56;
pub const PING_SIZE_RANGE: (i64, i64) = (28, 65507);
pub const TRACE_MAX_HOPS: i64 = 30;

/// An IPv4 or an IPv6 address, as its web's patterns take them (ipv4Address, ipv6Address: without a
/// zone).
pub fn valid_ip(text: &str) -> bool {
    WEB_IPV4_RE.is_match(text) || web_ipv6_ok(text)
}

/// A message with the two ends of a range.
pub fn between(text: &str, (low, high): (i64, i64)) -> String {
    let ends = [
        ("low", Arg::Num(low.to_string())),
        ("high", Arg::Num(high.to_string())),
    ];
    tr(text, &ends)
}

/// What the web says of a value of its Network Ping (the destination, the packet count and the packet
/// size), or `None`.
pub fn ping_problem(field: &str, value: &Value) -> Result<Option<String>, String> {
    let text = typed(value);
    if field == "ip" {
        return Ok(if text.is_empty() {
            Some(tr("Destination IP is required", &[]))
        } else {
            (!valid_ip(&text)).then(|| tr("Destination IP is invalid", &[]))
        });
    }
    let n = whole_number(&text)?;
    if field == "count" {
        let low = n_("Packet count must be greater than or equal to {min}");
        return Ok(if text.is_empty() {
            Some(tr("Packet count is required", &[]))
        } else {
            let one = [("min", Arg::Num("1".to_owned()))];
            (!n.is_some_and(|n| n >= 1)).then(|| tr(low, &one))
        });
    }
    if text.is_empty() {
        return Ok(Some(tr("Packet size is required", &[])));
    }
    let inside = n.is_some_and(|n| (PING_SIZE_RANGE.0..=PING_SIZE_RANGE.1).contains(&n));
    let out = n_("Packet size must be between {low} and {high}");
    Ok((!inside).then(|| between(out, PING_SIZE_RANGE)))
}

/// The web's results of the replies (its PingView).
pub struct PingStats {
    pub sent: usize,
    pub received: usize,
    /// In %.
    pub loss: i64,
    /// The minimum and the maximum time (ms), as the reply wrote it; and the average.
    pub min: Value,
    pub max: Value,
    pub avg: f64,
}

pub fn ping_stats(results: &[&Map<String, Value>]) -> Result<PingStats, String> {
    const NO_LOW: f64 = 999_999.0;
    let (mut received, mut loss, mut avg) = (0, 0, 0.0);
    let mut low = (NO_LOW, Value::from(NO_LOW));
    let mut high = (0.0, Value::from(0.0));
    for (sent, r) in (1..).zip(results) {
        if some(r, "timeout").is_none() {
            received += 1;
            let time = item(r, "time")?;
            let error = || {
                let kinds = [time, &high.1].map(py::py_type);
                format!(
                    "TypeError: '>' not supported between instances of '{}' and '{}'",
                    kinds[0], kinds[1]
                )
            };
            let ms = number(time)?.ok_or_else(error)?;
            if ms > high.0 {
                high = (ms, time.clone());
            }
            if ms < low.0 {
                low = (ms, time.clone());
            }
            avg += (ms - avg) / received as f64;
        }
        if sent > received {
            loss = js_round((100 * (sent - received)) as f64 / sent as f64)?;
        }
    }
    Ok(PingStats {
        sent: results.len(),
        received,
        loss,
        min: if low.0 == NO_LOW { 0.into() } else { low.1 },
        max: high.1,
        avg: js_round(100.0 * avg)? as f64 / 100.0,
    })
}

/// Its table of replies (host, time, TTL) and its results.
pub fn ping_text(results: &[&Map<String, Value>]) -> Result<String, String> {
    let mut lines = vec![format!(
        "{:<40} {:<18} TTL",
        tr("Host", &[]),
        tr("Time", &[])
    )];
    for r in results {
        let timeout = some(r, "timeout").is_some();
        let time = if some(r, "error").is_some() {
            tr("Network error", &[])
        } else if timeout {
            tr("Request timeout", &[])
        } else {
            format!("{} ms", js_str(item(r, "time")?))
        };
        let ttl = if timeout {
            String::new()
        } else {
            js_str(get(r, "ttl"))
        };
        let line = format!("{:<40.40} {time:<18} {ttl}", text(r, "host"));
        lines.push(line.trim_end_matches(py::py_isspace).to_owned());
    }
    if results.is_empty() {
        lines.push(tr("No data available.", &[]));
    }
    let s = ping_stats(results)?;
    let loss = [
        ("loss", Arg::Num(s.loss.to_string())),
        ("received", Arg::Num(s.received.to_string())),
        ("total", Arg::Num(s.sent.to_string())),
    ];
    let times = [
        ("min", Arg::Num(js_str(&s.min))),
        ("avg", Arg::Num(js_str(&s.avg.into()))),
        ("max", Arg::Num(js_str(&s.max))),
    ];
    let packets = n_(concat!(
        "Packet Loss: {loss}% ({received} of {total} packets ",
        "received)"
    ));
    lines.extend([
        String::new(),
        tr(packets, &loss),
        tr("Min / Avg / Max: {min} / {avg} / {max} ms", &times),
    ]);
    Ok(lines.join("\n"))
}

/// Its Traceroute asks for a destination host, and nothing more of it.
pub fn trace_problem(value: &Value) -> Option<String> {
    typed(value)
        .is_empty()
        .then(|| tr("Destination host is required", &[]))
}

/// One hop as its web shows it: the times joined, or * · * · * with no answer.
pub fn trace_row(res: &Map<String, Value>) -> Result<Value, String> {
    let hop = get(res, "hop");
    if some(res, "timeout").is_some() {
        return Ok(json!({"hop": hop, "host": "", "ip": "", "responses": "* · * · *"}));
    }
    let times: Vec<String> = each(res, "rtts")?.iter().map(js_str).collect();
    let (host, ip) = (text(res, "hostname"), text(res, "ip"));
    Ok(json!({"hop": hop, "host": host, "ip": ip, "responses": times.join(" · ")}))
}

/// Its table of hops (#, host, IP, response) and, if it failed, why. `rows` are `trace_row`'s.
pub fn trace_text(rows: &[&Map<String, Value>], error: Option<&str>) -> Result<String, String> {
    let (host, response) = (tr("Host", &[]), tr("Response", &[]));
    let mut lines = vec![format!("{:>3}  {host:<32} {:<16} {response}", "#", "IP")];
    for r in rows {
        let [host, ip, times] = ["host", "ip", "responses"].map(|key| item(r, key).map(py::py_str));
        let hop = js_str(item(r, "hop")?);
        lines.push(format!("{hop:>3}  {:<32.32} {:<16} {}", host?, ip?, times?));
    }
    let error = error.filter(|error| !error.is_empty());
    if rows.is_empty() && error.is_none() {
        lines.push(tr("No data available.", &[]));
    }
    if let Some(error) = error {
        lines.extend([String::new(), format!("{}: {error}", tr("Error", &[]))]);
    }
    Ok(lines.join("\n"))
}
