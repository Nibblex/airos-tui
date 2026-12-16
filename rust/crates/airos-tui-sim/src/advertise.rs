//! What the device tells its network, more of `device.py`'s `Device`: its answer to Ubiquiti
//! discovery and its CDP and LLDP announcements. `discovery.rs` and `announce.rs` send them.

use airos_tui_sim_data::port::tables;
use airos_tui_sim_frames::port::frames::{LLDP_TRUE, ip_bytes};
use airos_tui_sim_frames::port::{cdp_frame, lldp_frame};

use crate::clock;
use crate::config::{get, get_or};
use crate::device::Device;
use crate::pyint::int_of_float;

/// `MODEL[version]` or `FIRMWARE[version]`.
fn by_version(table: &[(i64, &'static str)], version: i64) -> &'static str {
    table
        .iter()
        .find(|(v, _)| *v == version)
        .map_or("", |(_, text)| text)
}

/// `bytes.fromhex(MAC)`.
fn mac_bytes() -> Vec<u8> {
    let digits: Vec<u8> = tables::MAC
        .chars()
        .filter_map(|c| c.to_digit(16)?.try_into().ok())
        .collect();
    digits
        .chunks(2)
        .map(|pair| pair[0] << 4 | pair[1])
        .collect()
}

/// `n.to_bytes(size, "big")`'s error for an int that does not fit.
fn too_big<E>(_: E) -> String {
    "OverflowError: int too big to convert".to_owned()
}

/// Discovery's TLV: `bytes([kind]) + len(value).to_bytes(2, "big") + value`, appended to `out`.
fn discovery_tlv(out: &mut Vec<u8>, kind: u8, value: &[u8]) -> Result<(), String> {
    out.push(kind);
    out.extend(u16::try_from(value.len()).map_err(too_big)?.to_be_bytes());
    out.extend(value);
    Ok(())
}

impl Device {
    /// Its host name: `c.get("resolv.host.1.name") or "airOS"`.
    pub(crate) fn host_name(&self) -> &str {
        get_or(&self.running, "resolv.host.1.name", "airOS")
    }

    /// `discovery_reply()`: its answer to a v1 query of Ubiquiti discovery, `01 00`, the length of
    /// the rest, and its TLVs.
    pub fn discovery_reply(&self) -> Result<Vec<u8>, String> {
        let (c, mac) = (&self.running, mac_bytes());
        let mut ips = self.reachable_ips();
        if ips.is_empty() {
            ips.push("0.0.0.0".to_owned());
        }
        let up = int_of_float(clock::now() - self.boot)?.saturating_add(86400 * 3);
        let ap = get_or(c, "radio.1.mode", "").to_lowercase() == "master";
        let addresses: Vec<Vec<u8>> = ips
            .iter()
            .map(|ip| Ok([&mac[..], &ip_bytes(ip)?].concat()))
            .collect::<Result<_, String>>()?;
        if up < 0 {
            return Err("OverflowError: can't convert negative int to unsigned".to_owned());
        }
        let up = u32::try_from(up).map_err(too_big)?.to_be_bytes();
        let short_model = if self.version == 8 {
            "LBE-5AC-Gen2"
        } else {
            "NSM5"
        };
        let mut body = Vec::new();
        for address in &addresses {
            discovery_tlv(&mut body, 0x02, address)?;
        }
        for (kind, value) in [
            (0x01, &mac[..]),
            (0x0A, &up),
            (0x0B, self.host_name().as_bytes()),
            (0x0C, short_model.as_bytes()),
            (0x0D, get_or(c, "wireless.1.ssid", "").as_bytes()),
            (0x0E, &[if ap { 3 } else { 2 }]),
            (0x14, by_version(tables::MODEL, self.version).as_bytes()),
            (0x03, by_version(tables::FIRMWARE, self.version).as_bytes()),
        ] {
            discovery_tlv(&mut body, kind, value)?;
        }
        let length = u16::try_from(body.len()).map_err(too_big)?.to_be_bytes();
        Ok([&[1, 0], &length[..], &body].concat())
    }

    /// `announcements()`: the CDP and LLDP frames it would send now, as its configuration says: CDP
    /// if `discovery.cdp.status` is enabled; LLDP only on airOS 8, on unless
    /// `discovery.lldp.status` says otherwise.
    pub fn announcements(&self) -> Result<Vec<Vec<u8>>, String> {
        let (c, mac, name) = (&self.running, mac_bytes(), self.host_name());
        let (ips, port) = (self.reachable_ips(), "eth0".to_owned());
        let firmware = by_version(tables::FIRMWARE, self.version);
        let model = by_version(tables::MODEL, self.version);
        let mut out = Vec::new();
        if get(c, "discovery.cdp.status") == Some("enabled") {
            out.push(cdp_frame(
                mac.clone(),
                name.to_owned(),
                ips.clone(),
                port.clone(),
                firmware.to_owned(),
                model.to_owned(),
                180,
            )?);
        }
        let lldp = get(c, "discovery.lldp.status")
            .is_none_or(|status| LLDP_TRUE.contains(&status.to_lowercase().as_str()));
        if self.version == 8 && lldp {
            let description = format!("{model} {firmware}");
            out.push(lldp_frame(
                mac.clone(),
                mac,
                port,
                name.to_owned(),
                description,
                ips,
                240,
            )?);
        }
        Ok(out)
    }
}
