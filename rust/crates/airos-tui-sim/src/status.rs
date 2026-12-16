//! What `status.cgi` tells, each web's own, more of `device.py`'s `Device`: the link and its
//! stations, the PPPoE session, the interfaces, the services, the firewall and the power in use.

use airos_tui_sim_data::port::tables;
use serde_json::{Map, Value, json};

use crate::clock;
use crate::config::{Cfg, get, get_or, numbered};
use crate::device::Device;
use crate::pyfloat::{float_json, py_float};
use crate::pyint::{Int, int_of_float, nearest_i64};

/// `int(x) + 86400 * 3`, `status.cgi`'s uptime. Past `i64` it is the nearest one, where the Python
/// writes every digit: a known difference, which the maintainer accepted.
fn uptime(x: f64) -> Result<i64, String> {
    int_of_float(x)?; // (its errors)
    let up = (x.trunc() as i128).saturating_add(86400 * 3);
    Ok(nearest_i64(up))
}

impl Device {
    /// `radio_up()`: no netconf entry of `ath0` with `up` disabled.
    pub fn radio_up(&self) -> bool {
        let c = &self.running;
        !c.iter().any(|(k, v)| {
            v == "ath0"
                && numbered(k, "netconf.", ".devname")
                    .is_some_and(|n| get(c, &format!("netconf.{n}.up")) == Some("disabled"))
        })
    }

    /// `Device.v8_stations()`.
    pub fn v8_stations(&self) -> Result<Vec<Value>, String> {
        let now = clock::now();
        let kicked = self
            .kicked_until
            .get("68:D7:9A:11:22:33")
            .copied()
            .unwrap_or(0.0);
        if now < kicked || !self.radio_up() {
            return Ok(Vec::new());
        }
        let up = (now - self.boot).max(0.0);
        Ok(vec![json!({
            "mac": "68:D7:9A:11:22:33", "signal": -58, "rssi": 38, "noisefloor": -96,
            "chainrssi": [37, 34, 0], "distance": 1200, "lastip": "192.168.1.21",
            "uptime": 5400, "tx_latency": 2, "dl_avg_linkscore": 88,
            "ul_avg_linkscore": 92,
            "stats": {"rx_bytes": int_of_float(up * 250_000.0)?,
                      "tx_bytes": int_of_float(up * 500_000.0)?,
                      "rx_pps": 180, "tx_pps": 320},
            "airmax": {"dl_capacity": 210000, "ul_capacity": 190000,
                       "rx": {"cinr": 28, "usage": 31}, "tx": {"cinr": 27, "usage": 52}},
            "remote": {"hostname": "Client-North-01", "signal": -60, "rssi": 36,
                       "noisefloor": -96, "rx_chainmask": 3, "chainrssi": [35, 33, 0],
                       "platform": "LiteBeam 5AC",
                       "version": "WA.ar934x.v8.7.19.48279.250811.0636"}
        })])
    }

    /// `pppoe_state()`: `{"error": …}` or the session.
    pub fn pppoe_state(&self) -> Result<Value, String> {
        let entry = |c: &Cfg| -> Option<i64> {
            let k = (1..9).find(|m| get(c, &format!("ppp.{m}.status")) == Some("enabled"));
            if get(c, "ppp.status") == Some("enabled") {
                k
            } else {
                None
            }
        };
        let now = clock::now();
        let mut seen = &self.running;
        if self.version == 6
            && let Some(prev) = &self.prev_running
            && now < self.running_cfg_at
        {
            seen = prev;
        }
        if entry(seen).is_none() {
            return Ok(json!({"error": "PPPoE is not enabled."}));
        }
        let c = &self.running;
        let Some(k) = entry(c) else {
            return Ok(json!({"error": "Not connected"}));
        };
        if get(c, &format!("ppp.{k}.name")) != Some(tables::PPPOE_USER)
            || get(c, &format!("ppp.{k}.password")) != Some(tables::PPPOE_PASSWORD)
            || get(c, &format!("ppp.{k}.require.mppe128")) == Some("enabled")
            || now < self.ppp_up_at
        {
            return Ok(json!({"error": "Not connected"}));
        }
        let mut session: Map<String, Value> = tables::PPPOE_SESSION
            .iter()
            .map(|(k, v)| ((*k).to_owned(), json!(v)))
            .collect();
        session.insert(
            "duration".into(),
            json!(int_of_float(now - self.ppp_up_at)?),
        );
        Ok(Value::Object(session))
    }

    /// `Device.interfaces()`.
    pub fn interfaces(&self) -> Result<Vec<Value>, String> {
        let c = &self.running;
        let mut items: Vec<(&String, &String)> = c.iter().collect();
        items.sort();
        let mut out = Vec::new();
        for (key, dev) in items {
            let Some(n) = numbered(key, "netconf.", ".devname") else {
                continue;
            };
            let ip = self.iface_ip(n);
            let mut status = json!({"plugged": 1});
            if self.version == 8 {
                status["ipaddr"] = json!(ip);
                if dev.starts_with("ath") {
                    let up = (clock::now() - self.boot).max(0.0);
                    status["rx_bytes"] = json!(int_of_float(up * 250_000.0)?);
                    status["tx_bytes"] = json!(int_of_float(up * 500_000.0)?);
                }
            }
            let on = dev != "ath0" || self.radio_up();
            out.push(
                json!({"ifname": dev, "hwaddr": "68:D7:9A:98:FB:FF", "enabled": on,
                            "status": status}),
            );
        }
        let ppp = self.pppoe_state()?;
        if ppp.get("error").is_none() {
            let mut status = json!({"plugged": 1, "tx_bytes": 15628, "rx_bytes": 10677});
            if self.version == 8 {
                status["ipaddr"] = ppp.get("iplocal").cloned().unwrap_or(Value::Null);
            }
            out.push(
                json!({"ifname": "ppp0", "hwaddr": "00:00:00:00:00:00", "enabled": true,
                            "status": status}),
            );
        }
        Ok(out)
    }

    /// `_dhcpd_entries()`.
    pub(crate) fn dhcpd_entries(&self) -> Vec<String> {
        let c = &self.running;
        if get(c, "dhcpd.status") == Some("disabled") {
            return Vec::new();
        }
        let mut keys: Vec<&String> = c.keys().collect();
        keys.sort();
        keys.into_iter()
            .filter_map(|k| numbered(k, "dhcpd.", ".devname"))
            .filter(|n| get(c, &format!("dhcpd.{n}.status")) != Some("disabled"))
            .map(str::to_owned)
            .collect()
    }

    /// `airview_state()`: 0 disabled, 3 while the management radio has it, 2 running.
    pub fn airview_state(&self) -> i64 {
        if get(&self.running, "airview.status") == Some("disabled") {
            return 0;
        }
        if self
            .provmode_until
            .is_some_and(|until| until != 0.0 && clock::now() < until)
        {
            return 3;
        }
        2
    }

    fn services(&self) -> Value {
        let c = &self.running;
        let router = get_or(c, "netmode", "bridge") != "bridge";
        let dhcpc = get(c, "dhcpc.status") == Some("enabled")
            && (1..9).any(|m| get(c, &format!("dhcpc.{m}.status")) == Some("enabled"));
        json!({"dhcpc": dhcpc, "dhcpd": router && !self.dhcpd_entries().is_empty(),
               "dhcp6d_stateful": false, "pppoe": get(c, "ppp.status") == Some("enabled"),
               "airview": self.airview_state()})
    }

    fn firewall(&self) -> Value {
        let c = &self.running;
        let bridge = get_or(c, "netmode", "bridge") == "bridge";
        let on = |key: &str| get(c, key) == Some("enabled");
        json!({"iptables": !bridge && on("iptables.sys.fw.status"),
               "ebtables": bridge && on("ebtables.sys.fw.status"),
               "ip6tables": !bridge && on("ip6tables.sys.fw6.status"),
               "eb6tables": bridge && on("ebtables.sys.fw6.status")})
    }

    fn polling(&self) -> Result<Value, String> {
        let c = &self.running;
        let flex = Int::parse(get_or(c, "radio.1.polling_ff_flex", "0"))?;
        let dur = Int::parse(get_or(c, "radio.1.polling_ff_dur", "0"))?;
        let fixed = !dur.is_zero() && flex.is_zero();
        let mut out = json!({"dl_capacity": 210000, "ul_capacity": 190000, "fixed_frame": fixed,
                             "gps_sync": false,
                             "ff_cap_rep": get(c, "radio.1.ff_cap_rep") == Some("1")});
        if get(c, "radio.1.ptpmode") == Some("0") {
            out["flex_mode"] = flex.json();
        }
        if fixed {
            out["ff_frame_dur"] = dur.floor_div_1000().json();
        }
        Ok(out)
    }

    /// `effective_power()`: capped by the hardware and the country.
    pub fn effective_power(&self) -> Result<i64, String> {
        let c = &self.running;
        let field = |key: &str| get(&self.board, key).unwrap_or("");
        let lo = Int::parse(field("radio.1.txpower.min"))?.saturated();
        let hi = Int::parse(field("radio.1.txpower.max"))?.saturated();
        let mut power = Int::parse(get_or(c, "radio.1.txpower", "0"))?
            .saturated()
            .min(hi);
        let obey = get(c, "radio.1.reg_obey") == Some("enabled")
            && (self.version == 8 || get(c, "radio.1.obey").unwrap_or("enabled") == "enabled");
        if obey {
            let bw = Int::parse(get_or(c, "radio.1.chanbw", "20"))?.saturated();
            let freq = Int::parse(get_or(c, "radio.1.freq", "0"))?.saturated();
            let cc = match get(c, "radio.countrycode").filter(|v| !v.is_empty()) {
                Some(text) => json!(text),
                None => json!(484),
            };
            let chans = tables::channels(tables::cc(&cc)?);
            let mut eirps: Vec<i128> = chans
                .iter()
                .filter(|&&(f, _, w, _)| i128::from(w) == bw && i128::from(f) == freq)
                .map(|&(_, _, _, e)| i128::from(e))
                .collect();
            if eirps.is_empty() {
                eirps = chans
                    .iter()
                    .filter(|&&(_, _, w, _)| i128::from(w) == bw)
                    .map(|&(_, _, _, e)| i128::from(e))
                    .collect();
            }
            if let Some(max) = eirps.iter().max() {
                let gain = Int::parse(get_or(c, "radio.1.antenna.gain", "0"))?.saturated();
                let loss = Int::parse(get_or(c, "radio.1.cable.loss", "0"))?.saturated();
                power = power.min(max.saturating_sub(gain).saturating_add(loss));
            }
        }
        Ok(nearest_i64(lo.max(power)))
    }

    /// `status()`, each web's own.
    pub fn status(&self) -> Result<Value, String> {
        if self.version == 8 {
            self.status_v8()
        } else {
            self.status_v6()
        }
    }

    /// airOS 6's, the last part of `Device.status()`: its model ends in a space, its firmware is a
    /// constant, and its frequency a text (`None MHz` without `radio.1.freq`).
    fn status_v6(&self) -> Result<Value, String> {
        let c = &self.running;
        let ap = get(c, "radio.1.mode").unwrap_or("").to_lowercase() == "master";
        let up = uptime(clock::now() - self.boot)?;
        let host = json!({"hostname": self.host_name(),
                          "devmodel": "NanoStation M5 (simulated) ",
                          "fwversion": "v6.3.16", "fwprefix": "XW",
                          "netrole": get_or(c, "netmode", "bridge"), "uptime": up,
                          "cpuload": 100.0, "cputotal": 195292633, "cpubusy": 11092563,
                          "totalram": 63627264, "freeram": 42516480});
        let wireless = json!({
            "mode": if ap { "ap" } else { "sta" },
            "essid": get(c, "wireless.1.ssid"),
            "channel": 149,
            "frequency": format!("{} MHz", get(c, "radio.1.freq").unwrap_or("None")),
            "opmode": get_or(c, "radio.1.ieee_mode", "11naht20").to_uppercase(),
            "signal": -61, "rssi": 35, "noisef": -96, "rx_chainmask": 3,
            "chainrssi": [33, 31, 0],
            "txpower": self.effective_power()?, "distance": 750,
            "ccq": 987, "txrate": "130", "rxrate": "117", "security": "WPA2",
            "count": i64::from(self.radio_up()),
            "chanbw": Int::parse(get_or(c, "radio.1.chanbw", "20"))?.json(),
            "polling": {"quality": 86, "capacity": 62},
        });
        Ok(json!({"host": host, "wireless": wireless, "interfaces": self.interfaces()?}))
    }

    /// airOS 8's, the first part of `Device.status()`.
    fn status_v8(&self) -> Result<Value, String> {
        let c = &self.running;
        let now = clock::now();
        let ap = get(c, "radio.1.mode").unwrap_or("").to_lowercase() == "master";
        let up = uptime(now - self.boot)?;
        let name = self.host_name();
        let height = match get(c, "system.height").filter(|v| !v.is_empty()) {
            Some(text) => float_json(py_float(text)?),
            None => Value::Null,
        };
        let timestamp = (int_of_float(now * 1000.0)? as u64) & 0xFFFF_FFFF;
        let host = json!({"hostname": name, "devmodel": "LiteBeam 5AC (simulated)",
                          "fwversion": self.fw_version, "netrole": get_or(c, "netmode", "bridge"),
                          "uptime": up, "cpuload": 12.5, "totalram": 63447040,
                          "freeram": 19419136, "time": clock::local_time(now)?,
                          "timestamp": timestamp, "height": height});
        let ntpclient = if get(c, "ntpclient.status") == Some("enabled") {
            json!({"last_sync": clock::local_time(self.boot + 5.0)?})
        } else {
            json!({})
        };
        let portfw = get_or(c, "netmode", "bridge") != "bridge"
            && get(c, "iptables.sys.portfw.status") == Some("enabled");
        let unms = if self.unms_state == 2 {
            json!({"status": 2, "timestamp": "2026-11-08 10:00:00"})
        } else {
            json!({"status": self.unms_state})
        };
        let provmode = match self.provmode_until {
            Some(until) if until != 0.0 && now < until => {
                json!({"status": 2, "timeout": int_of_float(until - now)?})
            }
            _ => json!({}),
        };
        let mode = format!(
            "{}{}",
            if ap { "ap-" } else { "sta-" },
            if get(c, "radio.1.ptpmode") == Some("0") {
                "ptmp"
            } else {
                "ptp"
            }
        );
        let center = get(c, "radio.1.center.1.freq")
            .filter(|v| !v.is_empty())
            .or_else(|| get(c, "radio.1.freq").filter(|v| !v.is_empty()))
            .unwrap_or("0");
        let wireless = json!({
            "essid": get(c, "wireless.1.ssid"),
            "mode": mode,
            "hide_essid": i64::from(get(c, "wireless.1.hide_ssid") == Some("enabled")),
            "frequency": Int::parse(get_or(c, "radio.1.freq", "0"))?.json(),
            "center1_freq": Int::parse(center)?.json(),
            "chanbw": Int::parse(get_or(c, "radio.1.chanbw", "20"))?.json(),
            "ieeemode": get_or(c, "radio.1.ieee_mode", "11acvht20").to_uppercase(),
            "txpower": self.effective_power()?, "noisef": -92,
            "security": "WPA2", "distance": 1200, "rx_chainmask": 3,
            "count": self.v8_stations()?.len(),
            "polling": self.polling()?,
            "sta": self.v8_stations()?,
        });
        Ok(json!({
            "host": host,
            "ntpclient": ntpclient,
            "firewall": self.firewall(),
            "portfw": portfw,
            "services": self.services(),
            "unms": unms,
            "provmode": provmode,
            "wireless": wireless,
            "interfaces": self.interfaces()?,
        }))
    }
}
