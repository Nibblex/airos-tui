//! What gate does not see of `airos_tui/core/validation.py`, against the repository's `python3 -I`
//! (AD-37): the quick settings, their constants and `SERVICE_PORTS`. A configuration is read from
//! the text of a file on both sides. The texts use only characters that Unicode 15 (Python
//! 3.12's) already had.

use airos_tui_core_config::port::config::{Config, Flavor};
use airos_tui_core_validation::port::validation::{
    QUICK_SETTINGS, QUICK_WIRELESS, QuickSetting, SERVICE_PORTS,
};
use airos_tui_testing::{Rng, python, without_python};
use serde_json::{Value, json};

#[test]
fn no_test_here_passes_without_python() {
    let offline = ["a_new_ssid_and_a_wpa2_key_go_where_the_web_puts_them"];
    without_python("no_test_here_passes_without_python", &offline);
}

/// What a value is for each validator: of every length that a limit has, odd characters, and
/// hexadecimal.
fn values() -> Vec<String> {
    let mut values: Vec<String> = [
        "", " ", "a", "~", "\u{7f}", "ñ", "é", "x y", "-5", "20", "1.5",
    ]
    .map(String::from)
    .to_vec();
    for length in [1, 7, 8, 32, 33, 63, 64, 65] {
        values.extend(["x", "ñ", "f", "G", "\t"].map(|c| c.repeat(length)));
    }
    values
}

#[test]
fn the_constants_and_validators_are_pythons() {
    let script = r#"
from airos_tui.core.validation import QUICK_SETTINGS, QUICK_WIRELESS, SERVICE_PORTS
for values in lines():
    say([list(SERVICE_PORTS.items()), list(QUICK_WIRELESS),
         [[q.label, q.keys, q.create, list(q.also.items()), q.ap_prefers,
           [q.validate(v) for v in values]] for q in QUICK_SETTINGS]])
"#;
    let values = values();
    let quick = |q: &QuickSetting| {
        let validated: Vec<_> = values.iter().map(|v| (q.validate)(v)).collect();
        json!([q.label, q.keys, q.create, q.also, q.ap_prefers, validated])
    };
    let rust = json!([
        SERVICE_PORTS,
        QUICK_WIRELESS,
        QUICK_SETTINGS.iter().map(quick).collect::<Vec<_>>()
    ]);
    assert_eq!(rust, python(script, &[json!(values)])[0]);
}

/// The keys of the quick settings, and of the radio's mode, with values.
fn file(rng: &mut Rng) -> String {
    let keys = [
        "resolv.host.1.name",
        "resolv.host.1.status",
        "wireless.1.ssid",
        "wpasupplicant.profile.1.network.1.ssid",
        "aaa.1.ssid",
        "wireless.3.ssid",
        "aaa.1.wpa.psk",
        "wpasupplicant.profile.1.network.1.psk",
        "radio.1.txpower",
        "radio.1.mode",
        "wireless.2.ssid",
    ];
    let values = [
        "", "", "x", "made-up", "ñandú", "master", "Master", "MASTER", "managed", "20", " ",
    ];
    let lines = (0..rng.below(10)).map(|_| {
        let key = rng.pick(&keys);
        let value = rng.pick(&values);
        format!("{key}={value}\n")
    });
    lines.collect()
}

#[test]
fn the_quick_settings_read_and_write_as_pythons() {
    let script = r#"
from airos_tui.core.config import Config
from airos_tui.core.validation import QUICK_SETTINGS
for text, value in lines():
    out = []
    for q in QUICK_SETTINGS:
        cfg = Config(text)
        out.append([q.current(cfg), list(q.updates(cfg, value).items()), q.apply(cfg, value),
                    cfg.text()])
    say(out)
"#;
    let mut rng = Rng(0x5eed_9a11);
    let mut cases = vec![json!(["", "x"]), json!(["radio.1.mode=master\n", ""])];
    cases.extend(SCENARIOS.map(|text| json!([text, "made-up-1"])));
    for _ in 0..1500 {
        let value = rng.pick(&["new", "", "ñ", "made-up-key", "20"]);
        cases.push(json!([file(&mut rng), value]));
    }
    let (mut written, mut found) = (0, 0);
    for (case, answer) in cases.iter().zip(python(script, &cases)) {
        let (text, value) = (case[0].as_str().unwrap(), case[1].as_str().unwrap());
        let rust: Vec<Value> = QUICK_SETTINGS
            .iter()
            .map(|q| {
                let mut cfg = Config::new(text, Flavor::V8);
                let current = q.current(&cfg).map(str::to_owned);
                let updates: Vec<_> = q.updates(&cfg, value).into_iter().collect();
                let applied = q.apply(&mut cfg, value);
                written += applied.len();
                found += usize::from(current.as_deref().is_some_and(|v| !v.is_empty()));
                json!([current, updates, applied, cfg.text(None)])
            })
            .collect();
        assert_eq!(json!(rust), answer, "{case}");
    }
    assert!(written > 3000 && found > 1500, "{written} {found}");
}

/// E02-REQ-15's configurations: a station with no `aaa.1.ssid` and with one, and both WPA2 keys
/// on a station and on an access point.
const SCENARIOS: [&str; 4] = [
    "wireless.1.ssid=old\nwpasupplicant.profile.1.network.1.ssid=old\nradio.1.mode=managed\n",
    "aaa.1.ssid=old\nwireless.1.ssid=old\nwpasupplicant.profile.1.network.1.ssid=old\n\
     radio.1.mode=managed\n",
    "aaa.1.wpa.psk=ap-key\nwpasupplicant.profile.1.network.1.psk=station-key\n\
     radio.1.mode=managed\n",
    "aaa.1.wpa.psk=ap-key\nwpasupplicant.profile.1.network.1.psk=station-key\n\
     radio.1.mode=master\n",
];

/// E02-REQ-15, as the web saves them.
#[test]
fn a_new_ssid_and_a_wpa2_key_go_where_the_web_puts_them() {
    let [_, ssid, psk, _] = &QUICK_SETTINGS;
    let [station, with_aaa, psk_station, psk_ap] =
        SCENARIOS.map(|text| Config::new(text, Flavor::V8));
    let mut cfg = station.copy();
    let keys = ["wireless.1.ssid", "wpasupplicant.profile.1.network.1.ssid"];
    assert_eq!(ssid.apply(&mut cfg, "new"), keys);
    let updates: Vec<_> = ssid.updates(&with_aaa, "new").into_keys().collect();
    assert_eq!(updates, [keys[0], keys[1], "aaa.1.ssid"]);

    assert_eq!(psk.current(&psk_station), Some("station-key"));
    assert_eq!(psk.current(&psk_ap), Some("ap-key"));
    assert!(
        psk.updates(&Config::new("", Flavor::V8), "made-up-1")
            .is_empty()
    );
}
