//! What gate does not see of `airos_tui/device/network.py`, against the repository's `python3 -I`
//! (AD-37): `_network`, which stays in Python, and what the other units read of a network, from a
//! crate that is not this one (E02-REQ-19). And what the recording holds: configurations that are
//! plain dicts, with a router's `net_mode` (E02-REQ-13), and interfaces as the port writes them.
//! The texts use only characters that Unicode 15 (Python 3.12's) already had.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

use airos_tui_core_config::port::config::Config;
use airos_tui_device_network::port::ipv4::{self, Network};
use airos_tui_device_network::port::network::{self, Interface, Pppoe};
use airos_tui_device_network::port::problems;
use airos_tui_testing::{Rng, attempted, python, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["the_recording_is_of_dicts_and_routers"];
    without_python("no_live_test_here_passes_without_python", &offline);
}

const ADDRESSES: [&str; 14] = [
    "10.3.0.5",
    "10.3.0.0",
    "10.3.0.255",
    "0.0.0.0",
    "255.255.255.255",
    "192.168.1.20",
    "",
    "010.3.0.5",
    "10.3.0",
    "10.3.0.5.1",
    " 10.3.0.5",
    "10.3.0.256",
    "x",
    "10.3.0.5/24",
];
const MASKS: [&str; 26] = [
    "255.255.255.0",
    "255.0.255.0",
    "0.0.0.255",
    "24",
    "024",
    "0000000024",
    "0",
    "/0",
    "32",
    "33",
    "",
    "0.0.0.0",
    "255.255.255.255",
    "255.255.255.254",
    "255.255.0.0",
    "0.0.255.255",
    "1.0.0.0",
    "255.255.255.1",
    " 24",
    "+24",
    "24 ",
    "-1",
    "x",
    "255.255.255.0/24",
    "00255.255.255.0",
    "255.255.255.00",
];

/// What a test compares of a network, in Python's words: `str()`, its address, its prefix length
/// and its netmask.
fn shown(net: Option<Network>) -> Value {
    net.map_or(Value::Null, |net| {
        json!([
            net.to_string(),
            net.address().to_string(),
            net.prefix(),
            net.netmask().to_string()
        ])
    })
}

#[test]
fn network_is_pythons() {
    let script = r#"
from airos_tui.device.network import _network
for ip, mask in lines():
    n = _network(ip, mask)
    say(None if n is None else [str(n), str(n.network_address), n.prefixlen, str(n.netmask)])
"#;
    let mut cases: Vec<Value> = Vec::new();
    for ip in ADDRESSES {
        cases.extend(MASKS.map(|mask| json!([ip, mask])));
    }
    let mut rng = Rng(0x0ddb_a11e);
    for _ in 0..3000 {
        let octet = |rng: &mut Rng| rng.pick(&["0", "1", "10", "127", "128", "192", "254", "255"]);
        let ip: Vec<&str> = (0..4).map(|_| octet(&mut rng)).collect();
        let ones = u32::MAX.checked_shl(rng.below(33) as u32).unwrap_or(0);
        let mask = match rng.below(4) {
            0 => rng.below(40).to_string(),
            1 => Ipv4Addr::from(ones).to_string(),
            2 => Ipv4Addr::from(!ones).to_string(),
            _ => (0..4)
                .map(|_| octet(&mut rng))
                .collect::<Vec<_>>()
                .join("."),
        };
        cases.push(json!([ip.join("."), mask]));
    }
    let mut found = 0;
    for (case, answer) in cases.iter().zip(python(script, &cases)) {
        let [ip, mask] = [0, 1].map(|i| case[i].as_str().unwrap());
        let rust = ipv4::network(ip, mask);
        found += usize::from(rust.is_some());
        assert_eq!(shown(rust), answer, "{case}");
    }
    assert!(
        (1000..3000).contains(&found),
        "{found} networks: the cases hardly vary"
    );

    // E02-REQ-15.1, as the test of another crate gets them.
    let net = ipv4::network("10.3.0.5", "255.255.255.0").unwrap();
    let shown = (net.address(), net.prefix(), net.to_string());
    assert_eq!(
        shown,
        (Ipv4Addr::new(10, 3, 0, 0), 24, "10.3.0.0/24".into())
    );
    // (made with its host bits, which go; and with no prefix length past 32)
    assert_eq!(Network::new(Ipv4Addr::new(10, 3, 0, 5), 24), Some(net));
    assert_eq!(Network::new(Ipv4Addr::new(10, 3, 0, 5), 33), None);
    let all = Network::new(Ipv4Addr::new(10, 3, 0, 5), 0).unwrap();
    assert_eq!((all.to_string(), all.size()), ("0.0.0.0/0".into(), 1 << 32));
    assert_eq!(ipv4::network("10.3.0.5", "255.0.255.0"), None);
    assert_eq!(ipv4::network("", "24"), None);
}

/// What the units on top of this one read of a network, against `IPv4Network` and `IPv4Address`.
#[test]
fn a_network_holds_and_overlaps_as_ipaddress_says() {
    let script = r#"
import ipaddress
def net(text):
    try:
        return ipaddress.IPv4Network(text, strict=False)
    except ValueError:
        return None
for one, other, address in lines():
    n, o, a = net(one), net(other), ipaddress.IPv4Address(address)
    say(None if n is None else [str(n), str(n.network_address), str(n.broadcast_address),
                                n.num_addresses, a in n, o is not None and n.overlaps(o)])
"#;
    let mut rng = Rng(0xfeed_f00d);
    let mut texts: Vec<String> = ["10.3.0.0/24", "10.3.0.7", "10.3.0.0/0.0.0.255", "0.0.0.0/0"]
        .map(String::from)
        .to_vec();
    texts.extend(["10.3.0.0/24/1", "10.3.0.0/", "x/24", "10.3.0.0/33", ""].map(String::from));
    for _ in 0..40 {
        let octets = [10, 3, rng.below(3), rng.below(256)].map(|n| n.to_string());
        texts.push(format!("{}/{}", octets.join("."), rng.below(33)));
    }
    let mut cases = Vec::new();
    for _ in 0..4000 {
        let pick = |rng: &mut Rng| texts[rng.below(texts.len())].clone();
        let address = format!("10.3.{}.{}", rng.below(3), rng.below(256));
        cases.push(json!([pick(&mut rng), pick(&mut rng), address]));
    }
    let (mut held, mut overlapped) = (0, 0);
    for (case, answer) in cases.iter().zip(python(script, &cases)) {
        let [one, other, address] = [0, 1, 2].map(|i| case[i].as_str().unwrap());
        let address: Ipv4Addr = address.parse().unwrap();
        let rust = Network::parse(one).map_or(Value::Null, |n| {
            let overlaps = Network::parse(other).is_some_and(|o| n.overlaps(&o));
            held += usize::from(n.contains(address));
            overlapped += usize::from(overlaps);
            let (first, last) = (n.first().to_string(), n.last().to_string());
            json!([
                n.to_string(),
                first,
                last,
                n.size(),
                n.contains(address),
                overlaps
            ])
        });
        assert_eq!(rust, answer, "{case}");
    }
    assert!(held > 300 && overlapped > 300, "{held} {overlapped}");
}

/// `shift_into` and `prefix_len` take any text: the same as Python's, from texts of networks.
#[test]
fn shift_into_and_prefix_len_are_pythons() {
    let script = r#"
from airos_tui.device.network import parse_mask, prefix_len, shift_into
for address, old, new, mask in lines():
    say([shift_into(address, old, new), prefix_len(mask), parse_mask(mask)])
"#;
    let mut rng = Rng(0xa11ce);
    let mut cases = Vec::new();
    for _ in 0..3000 {
        let net = |rng: &mut Rng| match rng.below(3) {
            0 => {
                let (address, mask) = (rng.pick(&ADDRESSES), rng.pick(&MASKS));
                rng.pick(&[address, &format!("{address}/{mask}")])
                    .to_owned()
            }
            _ => {
                let address = rng.pick(&["10.3.0.0", "10.3.1.0", "10.4.0.128", "10.3.0.7"]);
                format!(
                    "{address}/{}",
                    rng.pick(&["24", "25", "16", "30", "32", "0.0.0.255"])
                )
            }
        };
        let address = rng.pick(&["10.3.0.7", "10.3.1.7", "10.3.0.255", "0.0.0.0", "x", ""]);
        cases.push(json!([
            address,
            net(&mut rng),
            net(&mut rng),
            rng.pick(&MASKS)
        ]));
    }
    let mut shifted = 0;
    for (case, answer) in cases.iter().zip(python(script, &cases)) {
        let [address, old, new, mask] = [0, 1, 2, 3].map(|i| case[i].as_str().unwrap());
        let moved = network::shift_into(address, old, new);
        shifted += usize::from(moved != address);
        let mask = (
            network::prefix_len(mask),
            network::parse_mask(mask).unwrap(),
        );
        assert_eq!(json!([moved, mask.0, mask.1]), answer, "{case}");
    }
    assert!(shifted > 100, "{shifted} addresses moved");
}

/// E02-REQ-13, 13.1: the recording's configurations are dicts that `Config::from_value` reads, a
/// router's `net_mode` is `router`, and each interface that it gives back is one that
/// `Interface` writes as the Python's.
#[test]
fn the_recording_is_of_dicts_and_routers() {
    let recording = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("cases.jsonl");
    let recording = std::fs::read_to_string(recording).expect("the recording");
    assert!(!recording.contains(r#""$object""#), "an object, not a dict");
    let (mut routers, mut configs, mut interfaces) = (0, 0, BTreeSet::new());
    for line in recording.lines() {
        let case: Value = serde_json::from_str(line).expect("a case");
        let (function, args, answer) = (case["fn"].as_str().unwrap(), &case["args"], &case["ok"]);
        if args[0].get("netconf.1.status").is_some() || args[0].get("netmode").is_some() {
            Config::from_value(&args[0]).expect("a configuration");
            configs += 1;
        }
        let mode = args[0].get("netmode").and_then(Value::as_str);
        if function == "net_mode" && mode.is_some_and(|mode| mode.to_lowercase() == "router") {
            assert_eq!(answer, "router", "{line}");
            routers += 1;
        }
        let given = match function {
            "net_iface" | "main_iface" if answer.is_object() => vec![answer.clone()],
            "net_ifaces" | "lan_ifaces" => answer.as_array().unwrap().clone(),
            _ => vec![],
        };
        for ifc in given {
            let read = Interface::from_value(&ifc).expect("an interface");
            assert_eq!(read.to_value(), ifc);
            interfaces.insert(read.to_value().to_string());
        }
    }
    assert!(
        routers >= 20 && configs > 4000,
        "{routers} routers, {configs} configurations"
    );
    assert!(
        interfaces
            .iter()
            .any(|ifc| ifc.contains(r#""guessed":true"#))
    );
}

/// The known difference of `core-config` (`docs/design.md`): the number of a key past 64 bits is an
/// error, in every function that looks for the number of a key. The Python goes on with it.
#[test]
fn an_index_beyond_i64_is_an_error() {
    let n = "99999999999999999999";
    let ifc = Interface {
        n: 1,
        devname: "eth0".into(),
        ..Interface::default()
    };
    let settings = network::pppoe_settings(&Config::default(), "eth0").unwrap();
    type Check = fn(&Config, &Interface, &Pppoe) -> Result<(), String>;
    let checks: [(&str, &str, Check); 20] = [
        ("netconf", "net_ifaces", |cfg, _, _| {
            network::net_ifaces(cfg).map(drop)
        }),
        ("netconf", "lan_ifaces", |cfg, _, _| {
            network::lan_ifaces(cfg).map(drop)
        }),
        ("netconf", "main_iface", |cfg, _, _| {
            network::main_iface(cfg, None).map(drop)
        }),
        ("netconf", "net_problems", |cfg, _, _| {
            problems::net_problems(cfg, None).map(drop)
        }),
        ("dhcpc", "ip_mode", |cfg, _, _| {
            network::ip_mode(cfg, "eth0").map(drop)
        }),
        ("dhcpc", "dhcp_fallback", |cfg, _, _| {
            network::dhcp_fallback(cfg, "eth0").map(drop)
        }),
        ("dhcpc", "plan_dhcp", |cfg, ifc, _| {
            network::plan_dhcp(cfg, ifc, "", "").map(drop)
        }),
        ("dhcpc", "plan_static", |cfg, ifc, _| {
            network::plan_static(cfg, ifc, "", "", "", "", "").map(drop)
        }),
        ("ppp", "ip_mode", |cfg, _, _| {
            network::ip_mode(cfg, "eth0").map(drop)
        }),
        ("ppp", "ppp_index", |cfg, _, _| {
            network::ppp_index(cfg, "eth0").map(drop)
        }),
        ("ppp", "pppoe_settings", |cfg, _, _| {
            network::pppoe_settings(cfg, "eth0").map(drop)
        }),
        ("ppp", "pppoe_limits", |cfg, ifc, _| {
            network::pppoe_limits(cfg, ifc, Some("v6")).map(drop)
        }),
        ("ppp", "plan_pppoe", |cfg, ifc, s| {
            network::plan_pppoe(cfg, ifc, s).map(drop)
        }),
        ("route", "default_route", |cfg, _, _| {
            network::default_route(cfg).map(drop)
        }),
        ("route", "describe_ip", |cfg, ifc, _| {
            network::describe_ip(cfg, ifc).map(drop)
        }),
        ("route", "plan_dhcp", |cfg, ifc, _| {
            network::plan_dhcp(cfg, ifc, "", "").map(drop)
        }),
        ("dhcpd", "dhcp_server", |cfg, _, _| {
            network::dhcp_server(cfg, "eth0").map(drop)
        }),
        ("dhcpd", "plan_lan", |cfg, ifc, _| {
            network::plan_lan(cfg, ifc, "", "", Some(["", "", ""])).map(drop)
        }),
        ("bridge", "bridge_of", |cfg, _, _| {
            network::bridge_of(cfg, "eth0").map(drop)
        }),
        ("iptables.sys.masq", "plan_pppoe", |cfg, ifc, s| {
            network::plan_pppoe(cfg, ifc, s).map(drop)
        }),
    ];
    let config = |prefix: &str| {
        json!({
            "netmode": "router", "dhcpc.status": "enabled", "ppp.status": "enabled",
            (format!("{prefix}.{n}.devname")): "eth0", (format!("{prefix}.{n}.status")): "enabled",
        })
    };
    let script = r#"
import airos_tui.device.network as N
IFC = {"n": 1, "devname": "eth0", "role": "", "ip": "", "netmask": "", "mtu": ""}
S = N.pppoe_settings({}, "eth0")
CALLS = {"net_ifaces": lambda c: N.net_ifaces(c), "lan_ifaces": lambda c: N.lan_ifaces(c),
         "main_iface": lambda c: N.main_iface(c), "net_problems": lambda c: N.net_problems(c),
         "ip_mode": lambda c: N.ip_mode(c, "eth0"), "dhcp_fallback": lambda c: N.dhcp_fallback(c, "eth0"),
         "plan_dhcp": lambda c: N.plan_dhcp(c, IFC, "", ""),
         "plan_static": lambda c: N.plan_static(c, IFC, "", "", "", "", ""),
         "ppp_index": lambda c: N.ppp_index(c, "eth0"), "pppoe_settings": lambda c: N.pppoe_settings(c, "eth0"),
         "pppoe_limits": lambda c: N.pppoe_limits(c, IFC, "v6"), "plan_pppoe": lambda c: N.plan_pppoe(c, IFC, S),
         "default_route": lambda c: N.default_route(c), "describe_ip": lambda c: N.describe_ip(c, IFC),
         "dhcp_server": lambda c: N.dhcp_server(c, "eth0"),
         "plan_lan": lambda c: N.plan_lan(c, IFC, "", "", True), "bridge_of": lambda c: N.bridge_of(c, "eth0")}
for cfg, function in lines():
    say(attempt(lambda: str(CALLS[function](cfg))))
"#;
    let inputs: Vec<Value> = checks
        .iter()
        .map(|(prefix, f, _)| json!([config(prefix), f]))
        .collect();
    for ((prefix, function, check), answer) in checks.iter().zip(python(script, &inputs)) {
        let cfg = Config::from_value(&config(prefix)).unwrap();
        let error = format!("ValueError: The number in {prefix}.{n} is too big for this version.");
        assert_eq!(
            check(&cfg, &ifc, &settings),
            Err(error),
            "{function} on {prefix}"
        );
        assert!(
            attempted(&answer).is_ok(),
            "the Python's {function} on {prefix}: {answer}"
        );
    }
}
