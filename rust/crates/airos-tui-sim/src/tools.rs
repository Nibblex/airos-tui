//! airOS 8's tools and live data (`device.py:278-351`, `:412-414`, `:707-728`): ping,
//! traceroute, the speed test, discovery, the PPPoE restart and airView's reads. Every answer
//! comes from `sim-data`'s tables (`NEIGHBORS`, `SPEEDTEST_PEER`) and the device's state:
//! nothing is sent to the addresses the tools name (INV-3).

use std::cmp::Ordering;
use std::sync::LazyLock;

use airos_tui_sim_data::port::airview::airview_payload;
use airos_tui_sim_data::port::py;
use airos_tui_sim_data::port::tables;
use regex::Regex;
use serde_json::{Value, json};

use crate::clock;
use crate::device::{Device, Int, cmp_float_int, compiled, float_json, get, get_or, int_of_float};
use crate::pyfloat::{py_round, py_sum};

/// `Device.speedtest`: the speed test `start` began (its dict's four keys).
#[derive(Clone, Debug, PartialEq)]
pub struct Speedtest {
    pub ticket: i64,
    pub start: f64,
    pub duration: Int,
    pub direction: String,
}

/// `ping_answer`'s `[0-9.]+|[0-9A-Fa-f:]+`, for `re.fullmatch`.
static ADDRESS_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| compiled(r"\A(?:[0-9.]+|[0-9A-Fa-f:]+)\z"));

/// `trace_hop`'s `(?:[0-9]{1,3}\.){3}[0-9]{1,3}`, for `re.fullmatch`.
static IPV4_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| compiled(r"\A(?:[0-9]{1,3}\.){3}[0-9]{1,3}\z"));

fn full_match(re: &LazyLock<Option<Regex>>, text: &str) -> bool {
    re.as_ref().is_some_and(|re| re.is_match(text))
}

/// `NEIGHBORS.get(ip)`: its name, the ms of a ping and its TTL.
fn neighbor(ip: &str) -> Option<(&'static str, f64, i64)> {
    tables::NEIGHBORS
        .iter()
        .find(|(address, _)| *address == ip)
        .map(|(_, found)| *found)
}

/// The chars whose `str.isdigit()` is true beyond the decimal digits (`Numeric_Type=Digit`:
/// superscripts, circled digits…), Unicode 17.0 as CPython 3.15's (`py::UNICODE_VERSION`).
const DIGITS: [(u32, u32); 20] = [
    (0xb2, 0xb3),
    (0xb9, 0xb9),
    (0x1369, 0x1371),
    (0x19da, 0x19da),
    (0x2070, 0x2070),
    (0x2074, 0x2079),
    (0x2080, 0x2089),
    (0x2460, 0x2468),
    (0x2474, 0x247c),
    (0x2488, 0x2490),
    (0x24ea, 0x24ea),
    (0x24f5, 0x24fd),
    (0x24ff, 0x24ff),
    (0x2776, 0x277e),
    (0x2780, 0x2788),
    (0x278a, 0x2792),
    (0x10a40, 0x10a43),
    (0x10e60, 0x10e68),
    (0x11052, 0x1105a),
    (0x1f100, 0x1f10a),
];

/// `text.isdigit()`: not empty, and every char a decimal digit or one of `DIGITS`, which
/// `int()` then refuses.
pub fn py_isdigit(text: &str) -> bool {
    let digit = |c: char| {
        py::py_decimal(c).is_some()
            || DIGITS
                .iter()
                .any(|&(low, high)| (low..=high).contains(&u32::from(c)))
    };
    !text.is_empty() && text.chars().all(digit)
}

/// `min(xs)` or `max(xs)` of floats (`default=0`): the first item, replaced only by a strictly
/// smaller (or greater) one.
fn extreme(xs: &[f64], wanted: Ordering) -> Value {
    let mut items = xs.iter();
    let Some(&first) = items.next() else {
        return json!(0);
    };
    let best = items.fold(first, |best, &x| {
        if x.partial_cmp(&best) == Some(wanted) {
            x
        } else {
            best
        }
    });
    float_json(best)
}

fn floats(xs: &[f64]) -> Value {
    Value::Array(xs.iter().map(|&x| float_json(x)).collect())
}

/// `min(elapsed, duration)` of the speed test: a float, or the int duration.
enum Elapsed {
    Float(f64),
    Int(Int),
}

/// The speed test's figures (Mbps) of a direction: 0.0, then `round(base + scale × f(i), 2)`
/// for `i` from 1 to `n - 1`.
fn figures(n: i64, base: f64, scale: f64, f: fn(f64) -> f64) -> Vec<f64> {
    let mut xs = vec![0.0];
    xs.extend((1..n).map(|i| py_round(base + scale * f(i as f64), 2)));
    xs
}

impl Device {
    /// `own_ips()`: the values of its `netconf.N.ip` keys, in order.
    pub fn own_ips(&self) -> Vec<&str> {
        self.running
            .iter()
            .filter(|(k, _)| crate::device::numbered(k, "netconf.", ".ip").is_some())
            .map(|(_, v)| v.as_str())
            .collect()
    }

    /// `ping_answer(ip)` (`device.py:305-311`): `/pingtest_action.cgi`'s `code|host|time|ttl`,
    /// each ping a little slower than the last; `-4|` (no answer) for an address it does not
    /// know, `-1|` for a name.
    pub fn ping_answer(&mut self, ip: &str) -> String {
        let known = neighbor(ip);
        if known.is_some() || self.own_ips().contains(&ip) {
            let (_, ms, ttl) = known.unwrap_or(("", 0.05, 64));
            self.pings = self.pings.saturating_add(1);
            let time = py_round(ms + self.pings.rem_euclid(5) as f64 * 0.07, 3);
            return format!("0|{ip}|{}|{ttl}", py::float_repr(time));
        }
        if full_match(&ADDRESS_RE, ip) {
            "-4|"
        } else {
            "-1|"
        }
        .to_owned()
    }

    /// `trace_hop(target, hop, resolve)` (`device.py:313-332`): `/api/traceroute`'s hop toward
    /// the target (a name it knows too): its own network in one hop, a neighbour in four
    /// (`100.64.0.1` leaving a probe unanswered), any other address timing out past the
    /// provider.
    pub fn trace_hop(&self, target: &str, hop: &Int, resolve: bool) -> Value {
        let by_name = tables::NEIGHBORS
            .iter()
            .find(|(_, (name, _, _))| *name == target);
        let ip = by_name.map_or(target, |(address, _)| *address);
        if !full_match(&IPV4_RE, ip) {
            return json!({"error": "Unknown host"});
        }
        let route: Vec<Option<&str>> =
            if matches!(ip, "192.168.1.1" | "192.168.1.21") || self.own_ips().contains(&ip) {
                vec![Some(ip)]
            } else if neighbor(ip).is_some() {
                vec![Some("192.168.1.1"), None, Some("100.64.0.1"), Some(ip)]
            } else {
                let mut route = vec![Some("192.168.1.1"), None, Some("100.64.0.1")];
                route.extend([None; 27]);
                route
            };
        let here = match hop {
            Int::Small(n) if *n >= 1 => usize::try_from(*n - 1)
                .ok()
                .and_then(|at| route.get(at).copied().flatten()),
            _ => None,
        };
        let Some(here) = here else {
            return json!({"hop": hop.json(), "timeout": true, "target_ip": ip});
        };
        let (name, ms, _) = neighbor(here).unwrap_or((here, 0.05, 64));
        let mut rtts: Vec<Value> = [0.0, 0.11, 0.05]
            .iter()
            .map(|d| float_json(py_round(ms + d, 3)))
            .collect();
        if here == "100.64.0.1" {
            rtts[1] = json!("*");
        }
        json!({"hop": hop.json(), "ip": here, "hostname": if resolve { name } else { here },
               "timeout": false, "rtts": rtts, "last_hop": here == ip, "target_ip": ip})
    }

    /// `speedtest_status(ticket)` (`device.py:334-351`): the speed test in progress, as a real
    /// 8.7.25 answers it: state 5 while it runs and 9 at the end, about three figures a second of
    /// each direction, the first one 0. `elapsed` is Python's `min(elapsed, duration)`, which
    /// keeps the int duration once the test is over (and `round` keeps an int as it is).
    pub fn speedtest_status(&self, ticket: i64) -> Result<Value, String> {
        self.speedtest_status_at(ticket, clock::now())
    }

    /// `speedtest_status(ticket)` with `time.time()` at `now`.
    pub fn speedtest_status_at(&self, ticket: i64, now: f64) -> Result<Value, String> {
        let Some(t) = self.speedtest.as_ref().filter(|t| t.ticket == ticket) else {
            return Ok(json!({"ticket": ticket, "state": 0}));
        };
        let raw = (now - t.start) * self.speedtest_speedup;
        let elapsed = if cmp_float_int(raw, &t.duration) == Some(Ordering::Greater) {
            Elapsed::Int(t.duration.clone())
        } else {
            Elapsed::Float(raw)
        };
        let (scaled, done, duration) = match &elapsed {
            Elapsed::Float(x) => (
                *x * 3.3,
                matches!(
                    cmp_float_int(*x, &t.duration),
                    Some(Ordering::Greater | Ordering::Equal)
                ),
                float_json(py_round(*x, 1)),
            ),
            Elapsed::Int(d) => (d.to_f64()? * 3.3, true, d.json()),
        };
        let n = int_of_float(scaled)?.saturating_add(1);
        let rx = if t.direction != "tx" {
            figures(n, 152.4, 6.1, f64::sin)
        } else {
            Vec::new()
        };
        let tx = if t.direction != "rx" {
            figures(n, 121.7, 4.3, f64::cos)
        } else {
            Vec::new()
        };
        let mut out = json!({"ticket": ticket, "state": if done { 9 } else { 5 },
                             "duration": duration, "rx_speed": floats(&rx),
                             "tx_speed": floats(&tx)});
        for (side, xs) in [("rx", &rx), ("tx", &tx)] {
            out[format!("avg_{side}")] = if xs.is_empty() {
                json!(0)
            } else {
                float_json(py_round(py_sum(xs) / xs.len() as f64, 2))
            };
            out[format!("max_{side}")] = extreme(xs, Ordering::Greater);
            out[format!("min_{side}")] = extreme(xs, Ordering::Less);
        }
        Ok(out)
    }

    /// `discovered()` (`device.py:278-300`): what the antenna finds with Ubiquiti discovery, in
    /// the fields of the web's DiscoveryResultModel: the other end of the link and a router, at
    /// 127.0.0.x addresses.
    pub fn discovered(&self) -> Result<Vec<Value>, String> {
        let c = &self.running;
        let sta = get(c, "wireless.1.mode").unwrap_or("").starts_with("sta");
        let essid = get(c, "wireless.1.ssid").unwrap_or("");
        let mut out = Vec::new();
        for (i, s) in self.v8_stations()?.iter().enumerate() {
            let remote = s.get("remote").cloned().unwrap_or_else(|| json!({}));
            let field = |key: &str| remote.get(key).cloned().unwrap_or_else(|| json!(""));
            let ip = format!("127.0.0.{}", 21 + i);
            let uptime = int_of_float(clock::now() - self.boot)?.saturating_add(7200);
            out.push(json!({"hwaddr": s["mac"], "hostname": field("hostname"),
                            "wmode": if sta { 3 } else { 2 }, "essid": essid,
                            "product": field("platform"), "fwversion": field("version"),
                            "ipv4": ip, "uptime": uptime,
                            "addresses": [{"hwaddr": s["mac"], "ipv4": ip}]}));
        }
        out.push(
            json!({"hwaddr": "68:D7:9A:00:00:FE", "hostname": "Gateway", "wmode": 0,
                        "essid": "", "product": "EdgeRouter X",
                        "fwversion": "e50.v2.0.9-hotfix.7.5622731.230615.0857",
                        "ipv4": "127.0.0.254", "uptime": 864000,
                        "addresses": [{"hwaddr": "68:D7:9A:00:00:FE", "ipv4": "127.0.0.254"},
                                      {"hwaddr": "68:D7:9A:00:00:FF", "ipv4": "127.0.0.253"}]}),
        );
        Ok(out)
    }

    /// `pppoe_restart()`: the session comes back up in a second.
    pub fn pppoe_restart(&mut self) {
        self.ppp_up_at = clock::now() + 1.0;
        self.events.push("pppoe-restart".into());
    }

    /// `airview_data()` (`device.py:716-728`): while airView runs, a new read every
    /// `airview_period` seconds (one step per read, however long the gap); disabled, the last one
    /// again. Its bytes are `json.dumps` of `airview_payload(frame, freq or 5745, chanbw)`.
    pub fn airview_data(&mut self) -> Result<Vec<u8>, String> {
        let now = clock::now();
        if self.airview_state() == 2 && now - self.airview_at >= self.airview_period {
            self.airview_frame = self.airview_frame.checked_add(1).ok_or(py::INT_TOO_LARGE)?;
            self.airview_at = now;
            self.airview_cache = None;
        }
        if let Some(cache) = &self.airview_cache {
            return Ok(cache.clone());
        }
        let c = &self.running;
        let own = Int::parse(get_or(c, "radio.1.freq", "0"))?;
        let own = if own.is_zero() { Int::Small(5745) } else { own };
        let bw = Int::parse(get_or(c, "radio.1.chanbw", "20"))?;
        let payload = airview_payload(self.airview_frame, own_mhz(&own)?, width(&bw)?);
        let body = py::dumps(&payload, py::DEFAULT_SEPARATORS)?.into_bytes();
        self.airview_cache = Some(body.clone());
        Ok(body)
    }
}

/// `airview_payload` reads its channel only in `abs(mhz - own) <= bw / 2`. An int past `i64`
/// raises there as in Python when the float conversion overflows (`mhz - own`, then `bw / 2`);
/// otherwise it goes in as the nearest `i64` (story 1.6's accepted difference: ints past `i64`
/// saturate). That puts the channel off the grid, or a width over all of it, as the Python's
/// does, unless the other value is near or past `i64`'s range too.
fn own_mhz(own: &Int) -> Result<i64, String> {
    match own {
        Int::Small(value) => Ok(*value),
        Int::Big(_) => {
            own.to_f64()?;
            Ok(saturated(own))
        }
    }
}

/// `bw` for `bw / 2` (see `own_mhz`): Python's true division overflows only when the half does.
fn width(bw: &Int) -> Result<i64, String> {
    match bw {
        Int::Small(value) => Ok(*value),
        Int::Big(text) => {
            if half(text).parse::<f64>().is_ok_and(f64::is_infinite) {
                return Err("OverflowError: integer division result too large for a float".into());
            }
            Ok(saturated(bw))
        }
    }
}

fn saturated(value: &Int) -> i64 {
    match value {
        Int::Small(value) => *value,
        Int::Big(text) if text.starts_with('-') => i64::MIN,
        Int::Big(_) => i64::MAX,
    }
}

/// An int's decimal text halved, rounded toward zero (enough to tell whether `x / 2` overflows
/// a float: the bound is a whole number).
fn half(text: &str) -> String {
    let (sign, digits) = text.strip_prefix('-').map_or(("", text), |d| ("-", d));
    let mut out = String::with_capacity(digits.len());
    let mut carry = 0;
    for d in digits.bytes() {
        let value = carry * 10 + u32::from(d.wrapping_sub(b'0'));
        out.push(char::from(b'0' + (value / 2) as u8));
        carry = value % 2;
    }
    match out.trim_start_matches('0') {
        "" => "0".to_owned(),
        out => format!("{sign}{out}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pattern_compiles() {
        assert!(ADDRESS_RE.is_some());
        assert!(IPV4_RE.is_some());
    }

    #[test]
    fn isdigit_as_python() {
        assert!(py_isdigit("123"));
        assert!(py_isdigit("\u{b2}"));
        assert!(py_isdigit("\u{661}\u{662}"));
        assert!(!py_isdigit(""));
        assert!(!py_isdigit("1 "));
        assert!(!py_isdigit("-1"));
        assert!(!py_isdigit("\u{bd}"));
    }

    #[test]
    fn halves() {
        assert_eq!(half("21"), "10");
        assert_eq!(half("-1"), "0");
        assert_eq!(half("-3"), "-1");
        assert_eq!(half("1000000000000000000000"), "500000000000000000000");
    }
}
