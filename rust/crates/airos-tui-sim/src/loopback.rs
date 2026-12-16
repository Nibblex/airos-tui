//! The addresses where the simulator may listen: within 127.0.0.0/8 only (INV-3). One that is not a
//! number is never looked up.

use std::net::{Ipv4Addr, SocketAddrV4};

/// `inet_aton`'s reading of an IPv4 address (`127.1`, `0x7f.0.0.1`), as `bind` resolves a
/// numeric host; `None` for anything else, which is never looked up.
fn inet_aton(text: &str) -> Option<Ipv4Addr> {
    let parts: Vec<u64> = text
        .split('.')
        .map(|part| {
            let (digits, radix) =
                if let Some(hex) = part.strip_prefix("0x").or(part.strip_prefix("0X")) {
                    (hex, 16)
                } else if part.len() > 1 && part.starts_with('0') {
                    (&part[1..], 8)
                } else {
                    (part, 10)
                };
            if digits.is_empty() && radix != 8 {
                return None;
            }
            if digits.is_empty() {
                return Some(0);
            }
            u64::from_str_radix(digits, radix)
                .ok()
                .filter(|_| digits.chars().all(|c| c.is_ascii_hexdigit()))
        })
        .collect::<Option<_>>()?;
    let (head, last) = parts.split_at(parts.len().checked_sub(1)?);
    if head.len() > 3 || head.iter().any(|&p| p > 255) {
        return None;
    }
    let bits = 8 * (4 - head.len() as u32);
    if last[0] >= 1_u64 << bits {
        return None;
    }
    let value = head.iter().fold(0_u64, |acc, &p| acc << 8 | p) << bits | last[0];
    u32::try_from(value).ok().map(Ipv4Addr::from)
}

/// The address `(ip, port)`, within 127.0.0.0/8 only.
pub(crate) fn loopback(ip: &str, port: i64) -> Result<SocketAddrV4, String> {
    let port = u16::try_from(port).map_err(|_| "bind(): port must be 0-65535.".to_owned())?;
    let address = inet_aton(ip).ok_or_else(|| "[Errno -2] Name or service not known".to_owned())?;
    if address.octets()[0] != 127 {
        return Err("not within 127.0.0.0/8".to_owned());
    }
    Ok(SocketAddrV4::new(address, port))
}

#[cfg(test)]
mod tests {
    use super::inet_aton;
    use std::net::Ipv4Addr;

    #[test]
    fn numeric_hosts_as_inet_aton_reads_them() {
        assert_eq!(inet_aton("127.0.0.1"), Some(Ipv4Addr::new(127, 0, 0, 1)));
        assert_eq!(inet_aton("127.1"), Some(Ipv4Addr::new(127, 0, 0, 1)));
        assert_eq!(inet_aton("127.256"), Some(Ipv4Addr::new(127, 0, 1, 0)));
        assert_eq!(inet_aton("0x7f.0.0.010"), Some(Ipv4Addr::new(127, 0, 0, 8)));
        for bad in [
            "",
            "127.0.0.1.1",
            "127.x",
            "localhost",
            "127.0.0.256",
            "127..1",
            "09.1",
        ] {
            assert_eq!(inet_aton(bad), None, "{bad}");
        }
    }
}
