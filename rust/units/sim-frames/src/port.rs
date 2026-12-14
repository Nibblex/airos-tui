//! The Rust port of `airos_simulator/frames.py`: the CDP and LLDP announcements a real antenna
//! sends by itself, as the frames udapi-bridge sends.
//!
//! This file holds only the two recorded exports: `rust-anything refresh` binds every `pub fn`
//! here (AD-24). The constants, the checksum and the TLV writers live in `port/frames.rs`;
//! Python's `int()` comes from `sim-data` (AD-25). Where several of Python's errors apply, each
//! export raises the one Python raises first.

#![forbid(unsafe_code)]

pub mod frames;

use frames::{CDP_MAC, LLDP_MAC, byte, cdp_tlv, checksum, ip_bytes, lldp_tlv, pack_h};

/// Port of `cdp_frame` (`airos_simulator/frames.py:20`): a CDPv2 announcement, 802.3 and
/// LLC/SNAP to `CDP_MAC`. Errors in Python's order: the addresses, each TLV's length, `ttl`, then
/// the payload's length.
///
/// `ttl` defaults to `180` in the source.
pub fn cdp_frame(
    src: Vec<u8>,
    device_id: String,
    addrs: Vec<String>,
    port: String,
    software: String,
    platform: String,
    ttl: i64,
) -> Result<Vec<u8>, String> {
    // `struct.pack("!I", len(addrs))`: no list in memory reaches 2^32 items.
    let mut addresses = (addrs.len() as u32).to_be_bytes().to_vec();
    for ip in &addrs {
        addresses.extend([1, 1, 0xCC, 0, 4]);
        addresses.extend(ip_bytes(ip)?);
    }
    let mut cdp = vec![2, 0, 0, 0];
    cdp_tlv(&mut cdp, 0x0001, device_id.as_bytes())?;
    cdp_tlv(&mut cdp, 0x0002, &addresses)?;
    cdp_tlv(&mut cdp, 0x0003, port.as_bytes())?;
    cdp_tlv(&mut cdp, 0x0004, &0x08_u32.to_be_bytes())?;
    cdp_tlv(&mut cdp, 0x0005, software.as_bytes())?;
    cdp_tlv(&mut cdp, 0x0006, platform.as_bytes())?;
    cdp[1] = byte(ttl)?;
    let sum = checksum(&cdp).to_be_bytes();
    cdp[2..4].copy_from_slice(&sum);
    let mut payload = vec![0xAA, 0xAA, 0x03, 0x00, 0x00, 0x0C, 0x20, 0x00];
    payload.extend(cdp);
    Ok([&CDP_MAC[..], &src, &pack_h(payload.len())?, &payload].concat())
}

/// Port of `lldp_frame` (`airos_simulator/frames.py:37`): an LLDPDU (IEEE 802.1AB) to `LLDP_MAC`:
/// chassis by MAC, port by name, TTL, system name and description, and the management addresses.
/// Errors in Python's order: chassis, port, `ttl`, the names, then the addresses.
///
/// `ttl` defaults to `240` in the source.
pub fn lldp_frame(
    src: Vec<u8>,
    chassis: Vec<u8>,
    port: String,
    hostname: String,
    description: String,
    addrs: Vec<String>,
    ttl: i64,
) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    lldp_tlv(&mut body, 1, &[&[4], &chassis[..]].concat())?;
    lldp_tlv(&mut body, 2, &[&[5], port.as_bytes()].concat())?;
    lldp_tlv(&mut body, 3, &pack_h(ttl)?)?;
    lldp_tlv(&mut body, 5, hostname.as_bytes())?;
    lldp_tlv(&mut body, 6, description.as_bytes())?;
    for ip in &addrs {
        let address = [&[5, 1][..], &ip_bytes(ip)?, &[2, 0, 0, 0, 0, 0]].concat();
        lldp_tlv(&mut body, 8, &address)?;
    }
    lldp_tlv(&mut body, 0, &[])?;
    Ok([&LLDP_MAC[..], &src, &0x88CC_u16.to_be_bytes(), &body].concat())
}
