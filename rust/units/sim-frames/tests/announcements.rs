//! The simulator's own announcements (E01-REQ-20.6): for each configuration, the frames that the
//! Python `Device.announcements()` sends equal the port's, called with the same arguments
//! (`device.py:810-822`: the MAC, the host name or `airOS`, the reachable IPs, `eth0`, the
//! firmware and the model) and choosing them as `announcements()` does, with `LLDP_TRUE`.
//!
//! The recording holds frames of the same shape with other values: these ones are spelled in
//! `sim-data`'s `tables.rs`, and the IPs in the catalog, which `gate`'s `literals` and `runtime`
//! read through the path dependencies. Without `python3` this test fails.

mod common;

use airos_tui_sim_frames::port::frames::LLDP_TRUE;
use airos_tui_sim_frames::port::{cdp_frame, lldp_frame};
use serde_json::{Value, json};

/// For each configuration `[version, mode, named, cdp, lldp]` (`None`: the key left out), the
/// arguments `announcements()` takes from the device, and its frames in hex.
const SCRIPT: &str = r#"
import json
from airos_simulator.data import FIRMWARE, MAC, MODEL
from airos_simulator.device import Device
for line in sys.stdin:
    version, mode, named, cdp, lldp = json.loads(line)
    d = Device(version, "ubnt", "ubnt", 0, 0, mode=mode)
    for key, value in (("discovery.cdp.status", cdp), ("discovery.lldp.status", lldp)):
        if value is None:
            d.running.pop(key, None)
        else:
            d.running[key] = value
    if not named:
        d.running.pop("resolv.host.1.name", None)
    name = d.running.get("resolv.host.1.name") or "airOS"
    print(json.dumps({"mac": list(bytes.fromhex(MAC)), "name": name, "ips": d.reachable_ips(),
                      "fw": FIRMWARE[version], "model": MODEL[version],
                      "frames": [frame.hex() for frame in d.announcements()]}))
"#;

const CDP: [Option<&str>; 3] = [Some("enabled"), Some("disabled"), None];
const LLDP: [Option<&str>; 9] = [
    None,
    Some("enabled"),
    Some("disabled"),
    Some("ON"),
    Some("Active"),
    Some("1"),
    Some("TRUE"),
    Some("enable"),
    Some("off"),
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn text(v: &Value, key: &str) -> Result<String, String> {
    v[key]
        .as_str()
        .map(str::to_owned)
        .ok_or(format!("no {key} in {v}"))
}

#[test]
fn the_ports_frames_are_the_devices_announcements() -> Result<(), String> {
    let mut configs = Vec::new();
    for version in [8, 6] {
        for mode in ["bridge", "router"] {
            for named in [true, false] {
                for cdp in CDP {
                    for lldp in LLDP {
                        configs.push((version, mode, named, cdp, lldp));
                    }
                }
            }
        }
    }
    let input: String = (configs.iter())
        .map(|c| format!("{}\n", json!([c.0, c.1, c.2, c.3, c.4])))
        .collect();
    let output = common::python(SCRIPT, &input)?;
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), configs.len());
    let mut frames = 0;
    for (&(version, _, _, cdp, lldp), line) in configs.iter().zip(lines) {
        let device: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let mac: Vec<u8> =
            serde_json::from_value(device["mac"].clone()).map_err(|e| e.to_string())?;
        let ips: Vec<String> =
            serde_json::from_value(device["ips"].clone()).map_err(|e| e.to_string())?;
        let (name, fw, model) = (
            text(&device, "name")?,
            text(&device, "fw")?,
            text(&device, "model")?,
        );
        let mut want = Vec::new();
        if cdp == Some("enabled") {
            let frame = cdp_frame(
                mac.clone(),
                name.clone(),
                ips.clone(),
                "eth0".into(),
                fw.clone(),
                model.clone(),
                180,
            )?;
            want.push(hex(&frame));
        }
        if version == 8 && lldp.is_none_or(|s| LLDP_TRUE.contains(&s.to_lowercase().as_str())) {
            let description = format!("{model} {fw}");
            let frame = lldp_frame(mac.clone(), mac, "eth0".into(), name, description, ips, 240)?;
            want.push(hex(&frame));
        }
        let got: Vec<String> =
            serde_json::from_value(device["frames"].clone()).map_err(|e| e.to_string())?;
        assert_eq!(want, got, "{line}");
        frames += got.len();
    }
    // CDP on: 2 versions × 2 modes × 2 names × 9 LLDP statuses; LLDP, airOS 8 only: 2 modes × 2
    // names × 3 CDP statuses × the 7 LLDP statuses that keep it on.
    assert_eq!(frames, 72 + 84);
    Ok(())
}
