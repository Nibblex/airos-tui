//! The messages of `airos_tui/device/wireless.py` in Spanish, against the repository's `python3 -I`
//! (INV-9): in English a `tr()` that is lost changes nothing. The language is the process's, so
//! this binary has no other test that reads a message.

use std::collections::BTreeSet;

use airos_tui_core_config::port::config::Config;
use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_wireless::port;
use airos_tui_device_wireless::port::page::wireless_state;
use airos_tui_testing::{python, without_python};
use serde_json::{Map, Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

/// The messages of a case, `[function, argument…]`.
fn messages(case: &Value) -> Vec<String> {
    let text = |i: usize| case[i].as_str().unwrap().to_owned();
    let answer = match text(0).as_str() {
        "ssid_problem" => port::ssid_problem(text(1), Some(text(2))).map(Vec::from_iter),
        "_v_wpa_psk" => port::_v_wpa_psk(text(1)).map(Vec::from_iter),
        _ => port::wireless_errors(case[1].clone(), case[2].clone()),
    };
    answer.unwrap()
}

/// Every one of `ssid_problem`, `_v_wpa_psk` and `wireless_errors`, those with another text inside
/// too: a RADIUS server's name, and the error of the backup SSID.
#[test]
fn every_message_is_pythons_in_spanish() {
    let script = r#"
from airos_tui.core.i18n import set_language
from airos_tui.device import wireless
assert set_language("es") == "es"
for function, *args in lines():
    answer = getattr(wireless, function)(*args)
    say(answer if isinstance(answer, list) else [answer])
"#;
    // What is wrong in each state, and how many messages it has.
    let eap = json!({"security": "wpa2", "wpa_auth": "WPA-EAP", "eap_user": "", "eap_pass": "",
                     "eap_anon": "ñ", "ap": false});
    let servers = json!({"security": "wpa2", "wpa_auth": "WPA-EAP", "ap": true, "acct_on": true,
                         "radius_ip": "x", "radius_port": 0, "radius_secret": "",
                         "acct_ip": "x", "acct_port": 0, "acct_secret": ""});
    let both = [
        (json!({"ssid": ""}), 1),
        (json!({"security": "wpa2", "psk": "short"}), 1),
        (servers, 6),
        (eap, 3),
        (json!({"ap": false, "ap_mac": "x"}), 1),
        (json!({"acl_rules": [{"mac": "x"}, {"mac": "X"}]}), 2),
        (json!({"ack_auto": false, "distance": -1}), 1),
    ];
    let v8 = [
        (json!({"antenna": -1, "obey": false}), 1),
        (json!({"gain": 41}), 1),
        (json!({"gain": 1, "loss": 2}), 1),
        (
            json!({"ap": false, "bk_on": true, "bk_mac": "x", "bk_security": "wpa2", "bk_psk": ""}),
            3,
        ),
        (
            json!({"ap": false, "bk_on": true, "bk_ssid": "made-up", "bk_security": "wpa2",
                "bk_wpa_auth": "WPA-EAP", "bk_user": "", "bk_pass": "", "bk_anon": "ñ"}),
            3,
        ),
    ];
    let mut cases = vec![
        (json!(["ssid_problem", "", "v8"]), 1),
        (json!(["ssid_problem", "ñ", "v6"]), 1),
        (json!(["_v_wpa_psk", "short"]), 1),
    ];
    let wrong = both.iter().flat_map(|wrong| [("v8", wrong), ("v6", wrong)]);
    for (web, (changes, count)) in wrong.chain(v8.iter().map(|wrong| ("v8", wrong))) {
        // (a page with nothing wrong, but for the changes)
        let mut state = wireless_state(&Config::default(), Some(web), &Map::new()).unwrap();
        state.extend(
            json!({"loss": 0, "antenna": 1})
                .as_object()
                .unwrap()
                .clone(),
        );
        let clean = json!(["wireless_errors", state, {}]);
        assert_eq!(messages(&clean), [""; 0], "{web}");
        state.extend(changes.as_object().unwrap().clone());
        cases.push((json!(["wireless_errors", state, {}]), *count));
    }

    let (cases, counts): (Vec<Value>, Vec<usize>) = cases.into_iter().unzip();
    let english: Vec<Vec<String>> = cases.iter().map(messages).collect();
    // (read here, as no unit includes a file from outside its crate)
    let catalog = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/airos-tui-catalog/locales/es.json");
    assert!(install(&std::fs::read_to_string(catalog).unwrap()));
    assert_eq!(set_language("es"), "es");
    let answers = python(script, &cases);
    for (i, case) in cases.iter().enumerate() {
        let spanish = messages(case);
        assert_eq!(json!(spanish), answers[i], "{case}");
        assert_eq!(
            (spanish.len(), english[i].len()),
            (counts[i], counts[i]),
            "{case}"
        );
        for (spanish, english) in spanish.iter().zip(&english[i]) {
            // (nor a part of it, such as the name of a server or the error inside)
            let mut parts = spanish.split(": ");
            assert!(parts.all(|part| !english.contains(part)), "{spanish}");
        }
    }
    // The SSID and the shared key, six of the servers, three of the user, the AP's MAC, two of the
    // ACL, the distance of each web, three of the antenna, and six of the backup SSID.
    let every: BTreeSet<&String> = english.iter().flatten().collect();
    assert_eq!(every.len(), 2 + 6 + 3 + 1 + 2 + 2 + 3 + 6, "{every:?}");
}
