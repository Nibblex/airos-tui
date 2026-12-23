//! The messages of `airos_tui/device/netmode.py` in Spanish, against the repository's `python3 -I`
//! (INV-9): in English a `tr()` that is lost changes nothing. The language is the process's, so this
//! binary has no other test that reads a message.

use std::collections::BTreeSet;

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_netmode::port;
use airos_tui_testing::{python, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

/// The messages of a case, `[function, argument…]`.
fn messages(case: &Value) -> Vec<String> {
    let (function, args) = (case[0].as_str().unwrap(), &case[1]);
    let answer = match function {
        "network_losses" => port::network_losses(args.clone(), "v8".to_owned()),
        _ => port::mgmt_vlan_problem(args.clone()).map(|problem| problem.into_iter().collect()),
    };
    answer.unwrap()
}

/// Every one of `network_losses`, alone, and of `mgmt_vlan_problem`.
#[test]
fn every_message_is_pythons_in_spanish() {
    let script = r#"
from airos_tui.core.i18n import set_language
from airos_tui.core.config import Config
from airos_tui.device import netmode
assert set_language("es") == "es"
for function, value in lines():
    if function == "network_losses":
        cfg = Config()
        for key, text in value.items():
            cfg.set(key, text)
        say(netmode.network_losses(cfg, "v8"))
    else:
        say([netmode.mgmt_vlan_problem(value)])
"#;
    let sections = [
        "iptables.sys.masq",
        "iptables.sys.portfw",
        "iptables.sys.fw",
        "ebtables.sys.fw",
        "iptables.sys.dmz",
        "vlan",
        "tshaper",
        "ppp",
        "dhcpd",
        "dhcprelay",
        "dhcp6d",
        "route6",
        "igmpproxy",
        "upnpd",
        "route.2",
    ];
    let mut cases: Vec<Value> = sections
        .map(|section| json!(["network_losses", { format!("{section}.status"): "enabled" }]))
        .into();
    cases.push(json!(["network_losses", {"netconf.1.alias.1.ip": "10.9.0.7"}]));
    cases.extend(["", "x", "4095"].map(|id| json!(["mgmt_vlan_problem", id])));

    let english: Vec<Vec<String>> = cases.iter().map(messages).collect();
    // (read here, as no unit includes a file from outside its crate)
    let catalog = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/airos-tui-catalog/locales/es.json");
    assert!(install(&std::fs::read_to_string(catalog).unwrap()));
    assert_eq!(set_language("es"), "es");
    let mut alike = BTreeSet::new();
    for ((case, english), python) in cases.iter().zip(&english).zip(python(script, &cases)) {
        let spanish = messages(case);
        assert_eq!(json!(spanish), python, "{case}");
        assert_eq!((spanish.len(), english.len()), (1, 1), "{case}");
        if spanish == *english {
            alike.insert(english[0].as_str());
        }
    }
    // The names that no language translates; every other message has to change.
    assert_eq!(alike, ["DMZ", "NAT", "PPPoE", "UPnP", "VLAN"].into());
}
