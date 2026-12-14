//! The frames' parts: the multicast addresses, LLDP's truth values, the checksum, the TLV writers
//! and the addresses' bytes, each raising Python's errors (AD-5).

use airos_tui_sim_data::port::py;

/// CDP's destination, `01:00:0c:cc:cc:cc`.
pub const CDP_MAC: [u8; 6] = [0x01, 0x00, 0x0c, 0xcc, 0xcc, 0xcc];

/// LLDP's destination, `01:80:c2:00:00:0e`.
pub const LLDP_MAC: [u8; 6] = [0x01, 0x80, 0xc2, 0x00, 0x00, 0x0e];

/// The `discovery.lldp.status` values that leave LLDP on, as udapi-bridge reads them (lower-cased).
pub const LLDP_TRUE: [&str; 6] = ["on", "enabled", "1", "enable", "active", "true"];

/// What `bytes()` raises for an int outside 0 to 255, however large.
const RANGE: &str = "ValueError: bytes must be in range(0, 256)";

/// `struct.pack("!H", n)`: `n` as two bytes, big-endian, or `struct.error` outside 0 to 65535.
/// The bindings raise that class only once `struct` is loaded: the wrapper package imports it, a
/// line added by hand to `python/airos_tui_sim_frames/__init__.py`.
pub fn pack_h(n: impl TryInto<u16>) -> Result<[u8; 2], String> {
    let n = n
        .try_into()
        .map_err(|_| "struct.error: 'H' format requires 0 <= number <= 65535".to_owned())?;
    Ok(n.to_be_bytes())
}

/// `bytes([n])`'s check of one int: the byte, or `ValueError` outside 0 to 255.
pub fn byte(n: i64) -> Result<u8, String> {
    u8::try_from(n).map_err(|_| RANGE.to_owned())
}

/// `bytes(int(x) for x in ip.split("."))`: each part through `int()`, then into a byte, in order;
/// any number of parts. An int beyond `i64` (`py::INT_TOO_LARGE`) is out of range here as in
/// Python, which gives it the same `ValueError`.
pub fn ip_bytes(ip: &str) -> Result<Vec<u8>, String> {
    ip.split('.')
        .map(|part| match py::py_int(part) {
            Err(error) if error == py::INT_TOO_LARGE => Err(RANGE.to_owned()),
            n => byte(n?),
        })
        .collect()
}

/// `_checksum`: the internet checksum, over 16-bit big-endian words, an odd length padded with a
/// zero byte.
pub fn checksum(data: &[u8]) -> u16 {
    let total: u64 = data
        .chunks(2)
        .map(|word| match word {
            [high, low] => u64::from(u16::from_be_bytes([*high, *low])),
            [high] => u64::from(*high) << 8,
            _ => 0,
        })
        .sum();
    let total = (total >> 16) + (total & 0xFFFF);
    !(total + (total >> 16)) as u16
}

/// CDP's TLV: `struct.pack("!HH", kind, 4 + len(value)) + value`, appended to `out`.
pub fn cdp_tlv(out: &mut Vec<u8>, kind: u16, value: &[u8]) -> Result<(), String> {
    out.extend(kind.to_be_bytes());
    out.extend(pack_h(4 + value.len())?);
    out.extend(value);
    Ok(())
}

/// LLDP's TLV: `struct.pack("!H", (kind << 9) | len(value)) + value`, appended to `out`; an OR, as
/// in the source, so only a value of 65,536 bytes or more fails.
pub fn lldp_tlv(out: &mut Vec<u8>, kind: usize, value: &[u8]) -> Result<(), String> {
    out.extend(pack_h((kind << 9) | value.len())?);
    out.extend(value);
    Ok(())
}
