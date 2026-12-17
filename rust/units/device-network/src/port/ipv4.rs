//! IPv4 networks, as Python's `ipaddress` reads and compares them (`IPv4Network` with
//! `strict=False`, `IPv4Address`): the one type of a network that the units give each other (C15).

use std::fmt;
use std::net::Ipv4Addr;

use airos_tui_core_config::port::py;

/// An IPv4 network: its first address and its prefix length. `new` and `parse` make one, so the
/// address has no host bits and the prefix length is 32 at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Network {
    address: Ipv4Addr,
    prefix: u8,
}

/// `IPv4Address(text)`: four decimal numbers up to 255, with no leading zero, and nothing else.
pub fn address(text: &str) -> Option<Ipv4Addr> {
    text.parse().ok()
}

/// `_network`: the network of `ip` with the netmask, host mask or prefix length `mask`, or `None`
/// where the Python's gives it.
pub fn network(ip: &str, mask: &str) -> Option<Network> {
    Network::parse(&format!("{ip}/{mask}"))
}

/// The prefix length of the ones of `bits`, if they are all in front.
fn ones(bits: u32) -> Option<u8> {
    let prefix = bits.leading_ones();
    (bits.count_ones() == prefix).then_some(prefix as u8) // (32 at most)
}

impl Network {
    /// The network of `address` with that prefix length, its host bits cleared (`strict=False`);
    /// `None` past 32.
    pub fn new(address: Ipv4Addr, prefix: u8) -> Option<Self> {
        let address = Ipv4Addr::from(u32::from(address) & Self::mask_bits(prefix)?);
        Some(Self { address, prefix })
    }

    /// The network's address, with no host bits: `network_address`, as `first`.
    pub fn address(&self) -> Ipv4Addr {
        self.address
    }

    /// `prefixlen`: from 0 to 32.
    pub fn prefix(&self) -> u8 {
        self.prefix
    }

    /// `IPv4Network(text, strict=False)`: an address, and after a `/` a prefix length, a netmask
    /// or a host mask; with none, the address alone.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('/');
        let (ip, mask, none) = (parts.next()?, parts.next(), parts.next());
        let ip = address(ip).filter(|_| none.is_none())?;
        let prefix = match mask {
            None => 32,
            // (with every digit that `int()` reads, up to its 4,300)
            Some(mask) if !mask.is_empty() && mask.bytes().all(|b| b.is_ascii_digit()) => {
                u8::try_from(py::py_int(mask).ok()?).ok()?
            }
            Some(mask) => {
                let bits = u32::from(address(mask)?);
                ones(bits).or_else(|| ones(!bits))?
            }
        };
        Self::new(ip, prefix)
    }

    /// The bits of a netmask of that prefix length; `None` past 32.
    fn mask_bits(prefix: u8) -> Option<u32> {
        let host = 32_u32.checked_sub(u32::from(prefix))?;
        Some(u32::MAX.checked_shl(host).unwrap_or(0))
    }

    /// The netmask's bits (a prefix length of 32 at most, as `new` keeps it).
    fn bits(&self) -> u32 {
        Self::mask_bits(self.prefix).unwrap_or(u32::MAX)
    }

    /// `netmask`.
    pub fn netmask(&self) -> Ipv4Addr {
        Ipv4Addr::from(self.bits())
    }

    /// `network_address`.
    pub fn first(&self) -> Ipv4Addr {
        self.address
    }

    /// `broadcast_address`.
    pub fn last(&self) -> Ipv4Addr {
        Ipv4Addr::from(u32::from(self.address) | !self.bits())
    }

    /// `num_addresses`.
    pub fn size(&self) -> u64 {
        u64::from(!self.bits()) + 1
    }

    /// `address in network`.
    pub fn contains(&self, address: Ipv4Addr) -> bool {
        (self.first()..=self.last()).contains(&address)
    }

    /// `overlaps`: whether they share an address.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.first() <= other.last() && other.first() <= self.last()
    }
}

/// As Python's `str()`: `10.3.0.0/24`.
impl fmt::Display for Network {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.address, self.prefix)
    }
}
