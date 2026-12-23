//! The labels of `airos_tui/device/graphs.py` in Spanish, against the repository's `python3 -I`
//! (INV-9, E03-REQ-23.3): in English a `tr()` that is lost changes nothing. The language is the
//! process's, so this binary has no other test that reads a message.

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_graphs::port::graphs::{LinkGraphs, chart_lines};
use airos_tui_testing::{python, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

/// A block of an antenna that was read four times, with `average` and without.
fn blocks(reads: &[Value]) -> [Vec<String>; 2] {
    let mut link = LinkGraphs::default();
    for read in reads {
        link.feed(read.as_object().unwrap()).unwrap();
    }
    [false, true].map(|average| chart_lines(&link.local, 40, average).unwrap())
}

#[test]
fn every_label_is_pythons_in_spanish() {
    let script = r#"
from airos_tui.core.i18n import set_language
from airos_tui.device.graphs import LinkGraphs, chart_lines
assert set_language("es") == "es"
for reads in lines():
    link = LinkGraphs()
    for read in reads:
        link.feed(read)
    say([chart_lines(link.local, 40, average) for average in (False, True)])
"#;
    let reads: Vec<Value> = (0..4)
        .map(|n| {
            json!({
                "host": {"uptime": 60 + n, "timestamp": 1000 * n},
                "wireless": {
                    "mode": "ap-ptmp", "polling": {"dl_capacity": 500, "ul_capacity": 90_000},
                    "sta": [{"mac": "02:00:00:00:00:01", "tx_latency": n}],
                },
                "interfaces": [{"ifname": "ath0", "status": {"rx_bytes": 1 + 9000 * n,
                                                             "tx_bytes": 1 + 80_000 * n}}],
            })
        })
        .collect();
    let english = blocks(&reads);
    // (read here, as no unit includes a file from outside its crate)
    let catalog = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/airos-tui-catalog/locales/es.json");
    assert!(install(&std::fs::read_to_string(catalog).unwrap()));
    assert_eq!(set_language("es"), "es");
    let spanish = blocks(&reads);
    assert_eq!(json!(spanish), python(script, &[json!(reads)])[0]);
    for (spanish, english) in spanish.iter().flatten().zip(english.iter().flatten()) {
        // (only the label changes)
        let [spanish, english] = [spanish, english].map(|line| line.chars().collect::<Vec<_>>());
        assert!(spanish[..15] != english[..15] && spanish[15..] == english[15..]);
    }
}
