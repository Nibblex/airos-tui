//! What the recording of `airos_tui/device/discovery.py` does not reach, against the repository's
//! `python3 -I` (AD-37): `target_problem` and `scan_ranges` with `getaddrinfo` replaced on both
//! sides, so no name goes to the network (INV-3); `read_arp` on tables of bytes; `_airos6_mac` on a
//! web's headers; what takes or gives an `IPv4Network` (`target_range`, `_local_for`, `query_plan`,
//! `_in_range`, `scan_addresses`); `_once_per_network`, and `_on_loopback` with the same resolver;
//! and what the recording holds. Every MAC, name and address is made up (INV-4).

use std::net::Ipv4Addr;

use airos_tui_device_discovery::port::plans::{self, BROADCAST, Interface};
use airos_tui_device_discovery::port::{packets, texts};
use airos_tui_testing::{Rng, attempt, python, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = [
        "bad_packets_give_what_came_before",
        "control_characters_are_spaces",
        "the_recording_holds_sets_and_whole_cut_and_oversized_packets",
    ];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// Each dict of `v` that has MACs (a device), wherever it is.
fn devices<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Array(items) => items.iter().for_each(|item| devices(item, out)),
        Value::Object(map) => {
            if let Some(macs) = map.get("macs") {
                out.push(macs);
            }
            map.values().for_each(|item| devices(item, out));
        }
        _ => {}
    }
}

/// E02-REQ-13: the recording holds every device's MACs as a set, Ubiquiti discovery's packets
/// whole, cut and oversized, empty datagrams and frames (E02-REQ-13.1), and no `{"$object": …}`,
/// which would stand for an object, not a dict.
#[test]
fn the_recording_holds_sets_and_whole_cut_and_oversized_packets() {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("cases.jsonl")).expect("the recording");
    assert!(!text.contains(r#""$object""#), "an object, not a dict");
    let (mut cut, mut whole, mut oversized, mut sets, mut empty) = (0, 0, 0, 0, [0, 0]);
    let mut webs = [0, 0];
    for line in text.lines() {
        let case: Value = serde_json::from_str(line).expect(line);
        for (i, name) in ["parse_discovery", "parse_neighbor_frame"]
            .into_iter()
            .enumerate()
        {
            empty[i] += usize::from(case["fn"] == name && case["args"][0]["$bytes"] == json!([]));
        }
        if case["fn"] == "parse_discovery" {
            let data: Vec<u8> = serde_json::from_value(case["args"][0]["$bytes"].clone()).unwrap();
            let declared = match data[..] {
                [_, _, high, low, ..] => 4 + ((usize::from(high) << 8) | usize::from(low)),
                _ => usize::MAX,
            };
            match data.len().cmp(&declared) {
                std::cmp::Ordering::Less => cut += 1,
                std::cmp::Ordering::Equal => whole += 1,
                std::cmp::Ordering::Greater => oversized += 1,
            }
        }
        if case["fn"] == "_active_entry" {
            let model = case["args"][2]["model"].as_str().unwrap_or_default();
            for (count, odd) in webs.iter_mut().zip(['\u{1b}', '\u{202e}']) {
                *count += usize::from(model.contains(odd));
            }
        }
        let mut found = Vec::new();
        devices(&case, &mut found);
        for macs in found {
            let items = macs["$set"].as_array();
            assert!(
                items.is_some_and(|items| items.iter().all(Value::is_string)),
                "{line}"
            );
            sets += 1;
        }
    }
    assert!(
        cut > 10 && whole > 100 && oversized > 10,
        "{cut} {whole} {oversized}"
    );
    assert!(sets > 5000, "{sets} devices");
    assert!(empty.iter().all(|&n| n > 0), "{empty:?} empty");
    assert!(
        webs.iter().all(|&n| n > 0),
        "{webs:?} webs' models with a control character and with one of no width"
    );
}

/// What the Python makes a space in what a device announces, by the number of its first and last
/// character: C0, DEL and C1, and the characters with no width of their own.
const SPACES: [(u32, u32); 11] = [
    (0, 0x1f),
    (0x7f, 0x9f),
    (0xad, 0xad),
    (0x61c, 0x61c),
    (0x180e, 0x180e),
    (0x200b, 0x200f),
    (0x2028, 0x202e),
    (0x2060, 0x206f),
    (0xfeff, 0xfeff),
    (0xfff9, 0xfffb),
    (0xe0000, 0xe007f),
];

/// Each character of those sets is a space in what a device announces, and no other is.
#[test]
fn control_characters_are_spaces() {
    for c in '\0'..=char::MAX {
        let number = u32::from(c);
        let control = (SPACES.iter()).any(|(first, last)| (*first..=*last).contains(&number));
        let expected = if control { ' ' } else { c };
        let (said, shown) = (format!("a{c}b"), format!("a{expected}b"));
        assert_eq!(packets::plain(&said), shown, "U+{number:04X}");
    }
    assert_eq!(packets::plain("\u{1b}[2J one\r\ntwo\0\n"), "[2J one  two");
    assert_eq!(packets::plain("\u{feff}\u{202e}evil\u{202c}"), "evil");
}

/// `SPACES` are the characters that the Python's `_plain` makes a space.
#[test]
fn the_characters_that_are_spaces_are_the_pythons() {
    let script = r#"
from airos_tui.device.discovery import _plain
for _ in lines():
    say([n for n in range(0x110000) if _plain(f"a{chr(n)}b") != f"a{chr(n)}b" or n == 32])
"#;
    let spaces = SPACES.iter().flat_map(|&(first, last)| first..=last);
    let mut spaces: Vec<u32> = spaces.chain([0x20]).collect();
    spaces.sort_unstable();
    assert_eq!(python(script, &[json!(null)]), [json!(spaces)]);
}

/// E02-REQ-13.1, as the Python reads them (`discovery.py`): a v1 answer cut inside a field keeps
/// what came before it, an LLDPDU with no TTL and an empty frame are none, and a CDP field with a
/// length of 3 ends the reading. No prefix of a packet, a frame or their bytes changed panics.
#[test]
fn bad_packets_give_what_came_before() {
    let mac: [u8; 6] = [0x02, 0x00, 0x00, 0xaa, 0xbb, 0x01];
    let mut answer = vec![1, 0, 0, 0, 0x01, 0, 6];
    answer.extend(mac);
    answer.extend([0x0b, 0, 9]);
    answer.extend(b"antena-1");
    let found = packets::parse_discovery(&answer, "10.3.0.5").expect("its MAC came whole");
    assert_eq!(
        (found["mac"].as_str(), found["hostname"].as_str()),
        (Some("02:00:00:AA:BB:01"), Some(""))
    );
    assert_eq!(found["macs"], json!({"$set": ["020000AABB01"]}));
    assert!(packets::parse_discovery(&answer[..9], "10.3.0.5").is_none());
    // (a chassis that is a MAC and a port, with no TTL)
    let mut lldp = vec![0x02, 0x07, 0x04];
    lldp.extend(mac);
    lldp.extend([0x04, 0x02, 0x05, 0x31]);
    assert!(packets::parse_lldp(&lldp, &mac).is_none());
    let cdp: [u8; 17] = [
        2, 180, 0, 0, 0, 1, 0, 3, b'x', 0, 3, 0, 8, b'e', b't', b'h', b'0',
    ];
    let found = packets::parse_cdp(&cdp, &mac).expect("a CDP packet");
    assert_eq!(
        (found["hostname"].as_str(), found["port"].as_str()),
        (Some(""), Some(""))
    );
    assert!(packets::parse_neighbor_frame(&[]).is_none());
    let mut rng = Rng(0x0d15_c0e7);
    for data in [answer.as_slice(), lldp.as_slice(), cdp.as_slice()] {
        for end in 0..=data.len() {
            let mut data = data[..end].to_vec();
            if !data.is_empty() && rng.below(2) == 0 {
                let at = rng.below(data.len());
                data[at] = rng.next() as u8;
            }
            packets::parse_discovery(&data, "10.3.0.5");
            packets::parse_lldp(&data, &mac);
            packets::parse_cdp(&data, &mac);
            packets::parse_neighbor_frame(&data);
        }
    }
}

/// The addresses the live tests draw from: a /16, a /25, a /30 and a /24, a /31 and a /32 (which
/// are not searched), two interfaces on one network, one too big to sweep, and one that is no
/// network. Some interfaces have more: two in a network inside their first one's, one in the same
/// network as the first one, and two that make no network.
const INTERFACES: [(i64, &str, &str, &str); 15] = [
    (2, "eth0", "10.3.0.9", "255.255.0.0"),
    (2, "eth0", "10.3.0.11", "255.255.255.0"),
    (2, "eth0", "10.3.0.12", "255.255.255.0"),
    (3, "wlan1", "192.168.1.100", "255.255.255.128"),
    (3, "wlan1", "192.168.1.101", "255.255.255.128"),
    (4, "br0", "192.0.2.6", "255.255.255.252"),
    (5, "eth0.10", "172.16.5.1", "255.255.255.254"),
    (6, "ppp0", "10.9.9.9", "255.255.255.255"),
    (7, "tun0", "10.3.0.10", "16"),
    (8, "x", "x", "255.0.0.0"),
    (8, "x", "x", "255.255.0.0"),
    (8, "x", "y", "255.0.0.0"),
    (9, "big", "10.200.0.1", "255.0.0.0"),
    (10, "eth1", "192.168.2.50", "255.255.255.0"),
    (11, "eth2", "10.4.0.1", "0.0.3.255"),
];

/// Some of `INTERFACES`, in their order.
fn some_interfaces(rng: &mut Rng) -> Vec<Interface> {
    let chosen = INTERFACES.iter().filter(|_| rng.below(3) == 0);
    let to_interface = |&(index, name, ip, mask): &(i64, &str, &str, &str)| Interface {
        index,
        name: name.to_owned(),
        ip: ip.to_owned(),
        mask: mask.to_owned(),
    };
    chosen.map(to_interface).collect()
}

/// An interface as the Python's tuple writes it in JSON.
fn as_list(i: &Interface) -> Value {
    json!([i.index, i.name, i.ip, i.mask])
}

/// The names that both resolvers know.
const NAMES: [(&str, &str); 4] = [
    ("antena-1.example", "192.0.2.10"),
    ("torre-sur.example", "10.3.0.77"),
    ("own.example", "10.3.0.9"),
    ("own-loopback.example", "127.0.1.1"),
];

/// `getaddrinfo` in place of the system's, for the Python: an address as it is, a name of `NAMES`,
/// and the classes of error that the system's gives, by one rule that `resolve` writes again: a NUL
/// is `ValueError`, a label empty or of more than 63 chars `UnicodeError`, any other name
/// `gaierror`.
const RESOLVER: &str = r#"
import ipaddress, socket
NAMES = dict(NAMES)
def getaddrinfo(host, port, family=0, type=0, proto=0, flags=0):
    if "\0" in host:
        raise ValueError("embedded null character")
    if any(not label or len(label) > 63 for label in host.split(".")):
        raise UnicodeError("label empty or too long")
    try:
        ip = str(ipaddress.IPv4Address(host))
    except ValueError:
        ip = NAMES.get(host)
    if ip is None:
        raise socket.gaierror(socket.EAI_NONAME, "Name or service not known")
    return [(socket.AF_INET, socket.SOCK_DGRAM, 17, "", (ip, port or 0))]
socket.getaddrinfo = getaddrinfo
"#;

/// The same resolver, for the Rust: the first IPv4 address, or the error as `<class>: <message>`.
fn resolve(name: &str) -> Result<Ipv4Addr, String> {
    if name.contains('\0') {
        return Err("ValueError: embedded null character".to_owned());
    }
    if (name.split('.')).any(|label| label.is_empty() || label.chars().count() > 63) {
        return Err("UnicodeError: label empty or too long".to_owned());
    }
    if let Ok(ip) = name.parse() {
        return Ok(ip);
    }
    match NAMES.iter().find(|(known, _)| *known == name) {
        Some((_, ip)) => Ok(ip.parse().unwrap()),
        None => Err("socket.gaierror: [Errno -2] Name or service not known".to_owned()),
    }
}

/// The resolver's script, with `NAMES`.
fn resolver() -> String {
    let names = serde_json::to_string(&NAMES).unwrap();
    RESOLVER.replace("dict(NAMES)", &format!("dict({names})"))
}

/// E02-REQ-15, E02-REQ-19: `target_problem` and `scan_ranges`, and `scan_addresses` on what that
/// gives, with the resolver replaced: a name that resolves, one that does not, one too long, one
/// with a NUL (`ValueError`); ranges inside this computer's networks, equal to them, outside, past
/// 1,024 addresses, `10.0.0.0/8`; broadcasts; this computer's own addresses.
#[test]
fn targets_are_pythons() {
    let script = format!(
        "{}{}",
        resolver(),
        r#"
from airos_tui.device import discovery
for case in lines():
    ifaces = [tuple(i) for i in case["ifaces"]]
    target = case["target"]
    def ranges():
        nets, notes = discovery.scan_ranges(target, ifaces)
        return [[str(n) for n in nets], notes, discovery.scan_addresses(nets, ifaces)]
    say([attempt(lambda: discovery.target_problem(target, ifaces)), attempt(ranges)])
"#
    );
    let long = format!("{}.example", "x".repeat(64));
    let mut targets = vec![
        BROADCAST,
        "10.3.255.255",
        "192.168.1.127",
        "192.168.2.255",
        "10.255.255.255",
        "10.3.0.0/16",
        "10.3.0.0/24",
        "10.3.4.0/22",
        "10.3.0.0/21",
        "10.0.0.0/8",
        "192.168.1.0/24",
        "192.168.1.64/26",
        "192.0.2.4/30",
        "192.0.2.6/31",
        "192.0.2.7/32",
        "172.16.5.0/31",
        "10.3.0.5 / 255.255.0.0",
        " 10.4.0.0/22 ",
        "10.0.0.0/33",
        "1.2.3/24",
        "10.3.0.5/0.0.0.255",
        "10.3.0.5",
        "192.0.2.6",
        "antena-1.example",
        "own.example",
        "nowhere.example",
        "bad\0name",
        "",
        "10.0.0.1:443",
        "http://[x",
        "\u{f1}and\u{fa}.example",
    ];
    targets.push(&long);
    let mut rng = Rng(0x7a49_e7a1);
    let mut cases = Vec::new();
    for target in targets {
        for _ in 0..8 {
            cases.push((target, some_interfaces(&mut rng)));
        }
    }
    let inputs: Vec<Value> = (cases.iter())
        .map(|(target, ifaces)| {
            let ifaces: Vec<Value> = ifaces.iter().map(as_list).collect();
            json!({"target": target, "ifaces": ifaces})
        })
        .collect();
    let (mut problems, mut swept) = (0, 0);
    for ((target, ifaces), answer) in cases.iter().zip(python(&script, &inputs)) {
        let problem = plans::target_problem(target, ifaces, resolve).map(|p| json!(p));
        let ranges = plans::scan_ranges(target, ifaces, resolve).map(|(nets, notes)| {
            let addresses = plans::scan_addresses(&nets, ifaces);
            swept += addresses.len();
            let nets: Vec<String> = nets.iter().map(ToString::to_string).collect();
            json!([nets, notes, addresses])
        });
        problems += usize::from(problem.as_ref().is_ok_and(|p| !p.is_null()));
        let rust = json!([attempt(problem), attempt(ranges)]);
        assert_eq!(rust, answer, "{target:?} {ifaces:?}");
    }
    assert!(
        problems > 60 && swept > 10_000,
        "{problems} problems, {swept} addresses"
    );
}

/// E02-REQ-82, E02-REQ-83: `_once_per_network` on any of those addresses, in any order, and
/// `_on_loopback` on targets inside 127.0.0.0/8, outside, around it and that do not resolve.
#[test]
fn networks_once_and_loopback_are_pythons() {
    let script = format!(
        "{}{}",
        resolver(),
        r#"
from airos_tui.device import discovery
for case in lines():
    if isinstance(case, str):
        say(discovery._on_loopback(case))
    else:
        say(discovery._once_per_network([tuple(i) for i in case]))
"#
    );
    let mut rng = Rng(0x0ce1_4e70);
    let lists: Vec<Vec<Interface>> = (0..300)
        .map(|_| {
            let mut some = some_interfaces(&mut rng);
            some.extend(some_interfaces(&mut rng));
            some
        })
        .collect();
    let long = format!("{}.example", "x".repeat(64));
    // (each with whether it is)
    let targets = [
        ("127.0.0.1", true),
        ("127.255.255.255", true),
        ("own-loopback.example", true),
        ("127.0.0.0/8", true),
        ("127.3.0.0/30", true),
        ("127.0.0.9 / 255.255.255.0", true),
        ("127.0.0.1/32", true),
        ("126.255.255.255", false),
        ("128.0.0.0", false),
        ("126.0.0.0/7", false),
        ("0.0.0.0/0", false),
        ("128.0.0.0/8", false),
        ("10.3.0.0/24", false),
        (BROADCAST, false),
        ("antena-1.example", false),
        ("nowhere.example", false),
        ("bad\0name", false),
        ("127.0.0.0/33", false),
        ("::1", false),
        ("", false),
        (&long, false),
    ];
    let mut inputs: Vec<Value> = (lists.iter())
        .map(|list| list.iter().map(as_list).collect())
        .collect();
    inputs.extend(targets.map(|(target, _)| json!(target)));
    let answers = python(&script, &inputs);
    let (once, loopback) = answers.split_at(lists.len());
    let mut left_out = 0;
    for (list, answer) in lists.iter().zip(once) {
        let ours = plans::once_per_network(list);
        left_out += list.len() - ours.len();
        let ours: Vec<Value> = ours.iter().map(as_list).collect();
        assert_eq!(json!(ours), *answer, "{list:?}");
    }
    assert!(left_out > 300, "{left_out} left out");
    for ((target, expected), answer) in targets.into_iter().zip(loopback) {
        assert_eq!(plans::on_loopback(target, resolve), expected, "{target:?}");
        assert_eq!(json!(expected), *answer, "{target:?}");
    }
}

/// E02-REQ-15.1: `target_range`, `_local_for`, `query_plan`, `_in_range` and `scan_addresses` on
/// ranges inside, equal to and outside this computer's networks, past 1,024 addresses, a /31 and a
/// /32, with this computer's own addresses among them.
#[test]
fn plans_and_networks_are_pythons() {
    let script = r#"
from airos_tui.device import discovery
for case in lines():
    ifaces = [tuple(i) for i in case["ifaces"]]
    t = case["target"]
    net = discovery.target_range(t)
    def plan():
        dests, per_iface, within = discovery.query_plan(t, ifaces)
        return [dests, per_iface, None if within is None else str(within)]
    if net is None:
        say([None, None, attempt(plan), None, None])
        continue
    in_range = [discovery._in_range(info, net) for info in case["infos"]]
    hosts = discovery.scan_addresses([net], ifaces) if net.num_addresses <= 4096 else None
    say([str(net), discovery._local_for(net, ifaces), attempt(plan), in_range, hosts])
"#;
    let targets = [
        "10.3.0.0/16",
        "10.3.0.0/24",
        "10.3.0.0/22",
        "10.3.0.0/15",
        "10.4.0.0/24",
        "10.4.0.0/22",
        "10.5.0.0/21",
        "192.168.1.0/25",
        "192.168.1.64/26",
        "192.168.1.0/24",
        "192.168.2.0/24",
        "192.0.2.4/30",
        "192.0.2.6/31",
        "192.0.2.7/32",
        "172.16.5.0/31",
        "10.9.9.9/32",
        "10.3.0.5/255.255.255.0",
        "10.3.0.5 / 16",
        "0.0.0.0/0",
        "10.0.0.0/8",
        "10.0.0.0/33",
        "10.3.0.5/0.0.0.255",
        BROADCAST,
        "10.3.255.255",
        "192.168.1.127",
        "10.3.0.5",
        "antena-1.example",
        "",
    ];
    const ADDRESSES: [&str; 10] = [
        "10.3.0.5",
        "10.4.0.20",
        "192.168.1.70",
        "192.168.1.200",
        "192.0.2.7",
        "",
        "x",
        "10.3.0.0",
        "0.0.0.0",
        "172.16.5.1",
    ];
    let mut rng = Rng(0x00e7_4a1d);
    let mut cases = Vec::new();
    for target in targets {
        for _ in 0..32 {
            let infos: Vec<Value> = (0..4)
                .map(|_| {
                    let addrs: Vec<&str> =
                        (0..rng.below(3)).map(|_| rng.pick(&ADDRESSES)).collect();
                    json!({"src": rng.pick(&ADDRESSES), "ip": rng.pick(&ADDRESSES), "addrs": addrs})
                })
                .collect();
            cases.push((target, some_interfaces(&mut rng), infos));
        }
    }
    let inputs: Vec<Value> = (cases.iter())
        .map(|(target, ifaces, infos)| {
            let ifaces: Vec<Value> = ifaces.iter().map(as_list).collect();
            json!({"target": target, "ifaces": ifaces, "infos": infos})
        })
        .collect();
    let (mut local, mut inside, mut narrowed) = (0, 0, 0);
    for ((target, ifaces, infos), answer) in cases.iter().zip(python(script, &inputs)) {
        let plan = plans::query_plan(target, ifaces).map(|(dests, per_iface, within)| {
            // (an interface in the range itself is not asked from its address in a wider one)
            let all = plans::target_range(target).map(|net| plans::local_for(&net, ifaces));
            narrowed += usize::from(all.is_some_and(|all| all.len() > per_iface.len()));
            let per_iface: Vec<Value> = per_iface.iter().map(as_list).collect();
            json!([dests, per_iface, within.map(|net| net.to_string())])
        });
        let rust = match plans::target_range(target) {
            None => json!([null, null, attempt(plan), null, null]),
            Some(net) => {
                let mine: Vec<Value> = plans::local_for(&net, ifaces).iter().map(as_list).collect();
                local += usize::from(!mine.is_empty());
                let in_range: Vec<bool> = (infos.iter())
                    .map(|info| plans::in_range(info.as_object().unwrap(), &net).unwrap())
                    .collect();
                inside += in_range.iter().filter(|&&yes| yes).count();
                let hosts = (net.size() <= 4096).then(|| plans::scan_addresses(&[net], ifaces));
                json!([net.to_string(), mine, attempt(plan), in_range, hosts])
            }
        };
        assert_eq!(rust, answer, "{target:?} {ifaces:?} {infos:?}");
    }
    assert!(
        local > 20 && inside > 50 && narrowed > 3,
        "{local} local, {inside} inside, {narrowed} narrowed"
    );
}

/// An ARP table of `/proc/net/arp`, or almost one: complete and incomplete entries, MACs of zeros
/// and cut, flags that are no number, lines that end in `\r\n` or `\r`, white space of every kind,
/// and bytes past ASCII.
fn arp_table(rng: &mut Rng) -> Vec<u8> {
    const FLAGS: [&str; 12] = [
        "0x2", "0x2", "0x2", "0x0", "0x6", "0x4", "2", "-0x1", "0x_2", "+0X3", "1_2", "-4",
    ];
    // (one of these empties the whole table: rarer, or few tables would have entries)
    const NO_NUMBER: [&str; 5] = ["0x", "_2", "2_", "0x__2", "zz"];
    const MACS: [&str; 7] = [
        "02:00:00:aa:bb:01",
        "02:00:00:aa:bb:02",
        "0A:00:00:AA:BB:03",
        "00:00:00:00:00:00",
        "02-00-00-aa-bb-04",
        "02:00:00:aa:bb",
        "zz",
    ];
    const IPS: [&str; 5] = [
        "10.3.0.5",
        "10.3.0.6",
        "192.168.1.70",
        "10.3.0.5",
        "10.3.0.\u{f1}",
    ];
    const DEVICES: [&str; 4] = ["eth0", "wlan1", "br0", "eth\u{f1}"];
    const SPACES: [&str; 6] = [" ", "   ", "\t", "\u{b}", "\u{c}", "\u{1c}"];
    const ENDS: [&str; 4] = ["\n", "\n", "\r\n", "\r"];
    let mut table =
        b"IP address       HW type     Flags       HW address            Mask     Device".to_vec();
    if rng.below(10) == 0 {
        return table;
    }
    table.extend(rng.pick(&ENDS).as_bytes());
    for _ in 0..rng.below(6) {
        let mut cols = vec![
            rng.pick(&IPS),
            "0x1",
            if rng.below(15) == 0 {
                rng.pick(&NO_NUMBER)
            } else {
                rng.pick(&FLAGS)
            },
            rng.pick(&MACS),
            "*",
            rng.pick(&DEVICES),
        ];
        cols.truncate(cols.len() - usize::from(rng.below(8) == 0));
        if rng.below(8) == 0 {
            cols.push("more");
        }
        let space = rng.pick(&SPACES);
        let mut line = cols.join(space).into_bytes();
        if rng.below(10) == 0 {
            line.push(0xff);
        }
        table.extend(line);
        table.extend(rng.pick(&ENDS).as_bytes());
    }
    table
}

/// E02-REQ-15: `read_arp`'s reading of a table, on its bytes.
#[test]
fn arp_tables_are_pythons() {
    let script = r#"
import os, tempfile
from airos_tui.device.discovery import read_arp
with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "arp")
    for data in lines():
        with open(path, "wb") as f:
            f.write(bytes(data))
        say([[ip, list(entry)] for ip, entry in read_arp(path).items()])
"#;
    let mut rng = Rng(0x0a49_7ab1);
    let mut tables: Vec<Vec<u8>> = vec![Vec::new(), b"IP address".to_vec()];
    tables.extend((0..2000).map(|_| arp_table(&mut rng)));
    let inputs: Vec<Value> = tables.iter().map(|data| json!(data)).collect();
    let (mut entries, mut emptied) = (0, 0);
    for (data, answer) in tables.iter().zip(python(script, &inputs)) {
        let table = plans::parse_arp(data);
        entries += table.len();
        emptied += usize::from(table.is_empty());
        let rust: Vec<Value> = (table.iter())
            .map(|(ip, (mac, device))| json!([ip, [mac, device]]))
            .collect();
        assert_eq!(json!(rust), answer, "{:?}", String::from_utf8_lossy(data));
    }
    assert!(
        entries > 1000 && emptied > 300,
        "{entries} entries, {emptied} empty"
    );
}

/// E02-REQ-15: `_airos6_mac` on the `Set-Cookie` values and the `Location`s of a web's answer.
#[test]
fn airos6_cookies_are_pythons() {
    let script = r#"
from email.message import Message
from airos_tui.device.discovery import _airos6_mac
for case in lines():
    headers = Message()
    for cookie in case["cookies"]:
        headers["Set-Cookie"] = cookie
    for location in case["locations"]:
        headers["Location"] = location
    say(_airos6_mac(headers))
"#;
    const COOKIES: [&str; 10] = [
        "AIROS_020000AABB01=abc; Path=/",
        "AIROS_0a0000aabb02=",
        "AIROS_020000AABB0=x",
        "AIROS_020000AABB01X=x",
        "session=1",
        "",
        "AIROS_=x",
        "xAIROS_020000AABB03=y; HttpOnly",
        "AIROS_020000",
        "00AABB04=z",
    ];
    const LOCATIONS: [&str; 5] = [
        "/cookiechecker?uri=/",
        "/login.cgi",
        "http://10.3.0.5/cookiechecker",
        "",
        "https://10.3.0.5/",
    ];
    let mut rng = Rng(0x0a1e_6c00);
    let cases: Vec<(Vec<&str>, Vec<&str>)> = (0..1000)
        .map(|_| {
            let cookies = (0..rng.below(4)).map(|_| rng.pick(&COOKIES)).collect();
            let locations = (0..rng.below(3)).map(|_| rng.pick(&LOCATIONS)).collect();
            (cookies, locations)
        })
        .collect();
    let inputs: Vec<Value> = (cases.iter())
        .map(|(cookies, locations)| json!({"cookies": cookies, "locations": locations}))
        .collect();
    let mut kinds = [0; 3];
    for ((cookies, locations), answer) in cases.iter().zip(python(script, &inputs)) {
        let found = plans::airos6_mac(cookies, locations.first().copied().unwrap_or_default());
        kinds[match found.as_deref() {
            None => 0,
            Some("") => 1,
            Some(_) => 2,
        }] += 1;
        assert_eq!(json!(found), answer, "{cookies:?} {locations:?}");
    }
    assert!(kinds.iter().all(|&n| n > 100), "{kinds:?}");
}

/// The four callers of `DISCOVERY_WMODES` (`discovery_line`, `format_discovered`, `discovery_json`
/// and `discovery_table`) on a `wmode` of every kind: one of the modes, by Python's equality, one
/// that is not, and those that do not hash (a list, a dict, a set, a tuple that holds one).
#[test]
fn wireless_modes_of_every_kind_are_pythons() {
    let script = r#"
from airos_tui.device import discovery
def dec(v):
    if isinstance(v, list):
        return [dec(x) for x in v]
    if isinstance(v, dict) and list(v) == ["$set"]:
        return {dec(x) for x in v["$set"]}
    if isinstance(v, dict) and list(v) == ["$tuple"]:
        return tuple(dec(x) for x in v["$tuple"])
    if isinstance(v, dict):
        return {k: dec(x) for k, x in v.items()}
    return v
def enc(v):
    if isinstance(v, (set, frozenset)):
        return {"$set": sorted(enc(x) for x in v)}
    if isinstance(v, tuple):
        return {"$tuple": [enc(x) for x in v]}
    if isinstance(v, list):
        return [enc(x) for x in v]
    if isinstance(v, dict):
        return {k: enc(x) for k, x in v.items()}
    return v
for d in lines():
    d = dec(d)
    say([attempt(lambda: discovery.discovery_line(d)),
         attempt(lambda: discovery.format_discovered(d)),
         attempt(lambda: enc(discovery.discovery_json(d))),
         attempt(lambda: discovery.discovery_table([d]))])
"#;
    let modes = [
        json!(2),
        json!(3.0),
        json!(1),
        json!(null),
        json!(true),
        json!("2"),
        json!([2]),
        json!({"a": 1}),
        json!({"$set": [2]}),
        json!({"$tuple": [2, 3]}),
        json!({"$tuple": [1, [2]]}),
        json!({"$tuple": [1, {"a": 1}]}),
        json!({"$tuple": [{"$tuple": [1, {"$set": [2]}]}]}),
    ];
    let devices: Vec<Value> = (modes.iter())
        .map(|mode| {
            json!({"ip": "10.3.0.5", "src": "10.3.0.5", "mac": "02:00:00:AA:BB:01",
                   "macs": {"$set": ["020000AABB01"]}, "addrs": ["10.3.0.5"],
                   "pairs": [{"$tuple": ["02:00:00:AA:BB:01", "10.3.0.5"]}],
                   "hostname": "antena-1", "model": "NanoStation", "platform": "", "fw": "",
                   "version": "", "essid": "made-up", "wmode": mode, "uptime": 61, "local": ""})
        })
        .collect();
    let mut refused = 0;
    for (d, answer) in devices.iter().zip(python(script, &devices)) {
        let d = d.as_object().unwrap();
        let line = texts::discovery_line(d, false).map(Value::from);
        refused += usize::from(line.is_err());
        let rust = json!([
            attempt(line),
            attempt(texts::format_discovered(d).map(Value::from)),
            attempt(texts::discovery_json(d)),
            attempt(texts::discovery_table(std::slice::from_ref(d)).map(Value::from)),
        ]);
        // (a Python before 3.14 says only `unhashable type: 'list'`)
        let older = answer.to_string().contains("TypeError: unhashable type: ");
        let rust = if older { before_3_14(rust) } else { rust };
        assert_eq!(rust, answer, "{}", d["wmode"]);
    }
    assert_eq!(refused, 6);
}

/// The port's error for a key that does not hash, which is CPython 3.15's (`TypeError: cannot use
/// 'tuple' as a dict key (unhashable type: 'list')`, from 3.14 on), as an older one writes it:
/// `TypeError: unhashable type: 'list'`.
fn before_3_14(v: Value) -> Value {
    match v {
        Value::String(text) => {
            let inner = text
                .strip_prefix("TypeError: cannot use ")
                .and_then(|rest| rest.split_once(" as a dict key (unhashable type: "))
                .map(|(_, inner)| inner.trim_end_matches(')').to_owned());
            Value::String(
                inner.map_or(text, |inner| format!("TypeError: unhashable type: {inner}")),
            )
        }
        Value::Array(items) => Value::Array(items.into_iter().map(before_3_14).collect()),
        other => other,
    }
}
