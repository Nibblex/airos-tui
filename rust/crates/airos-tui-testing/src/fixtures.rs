//! What the tests read of the repository, at run time, as no unit includes a file from outside its
//! crate: the catalog, and the fixtures and the simulator's configurations.

use serde_json::{Value, json};

use crate::python::{python, repository};

fn read(file: &str) -> String {
    std::fs::read_to_string(repository().join(file)).expect(file)
}

/// The text of the Rust's catalog of Spanish, which a test gives to `core-i18n`'s `install`.
pub fn catalog() -> String {
    read("rust/crates/airos-tui-catalog/locales/es.json")
}

/// The status of a real antenna, anonymized: an access point in PtP, with its station.
pub fn real_status() -> Value {
    let status = read("tests/fixtures/real/airos8.7.25-litebeam5ac-ap-ptp.status.json");
    serde_json::from_str(&status).expect("JSON")
}

/// A made-up status with every field that `status.py` reads (E03-REQ-15.12), in that wireless mode and
/// with those stations.
pub fn made_status(mode: &str, stations: &[Value]) -> Value {
    let port = json!({"plugged": true, "speed": 1000, "duplex": true, "snr": [28, 27, 30, 29],
                      "cable_len": 18, "tx_bytes": 31000000, "rx_bytes": 215000000,
                      "ipaddr": "192.0.2.2"});
    json!({
        "host": {"hostname": "tower", "devmodel": "LiteBeam 5AC", "fwprefix": "XC",
                 "fwversion": "v8.7.19", "netrole": "bridge", "time": "2026-12-01 10:00:00",
                 "uptime": 90061, "cpuload": 3.2816, "cputotal": 200, "cpubusy": 13,
                 "totalram": 67108864, "freeram": 21000000},
        "ntpclient": {"last_sync": "2026-12-01 09:00:00"},
        "unms": {"status": 2, "timestamp": "2026-12-01 09:30:00"},
        "gps": {"fix": 1, "sats": 9, "dop": 1.2, "lat": 10.5, "lon": 20.5, "alt": 87},
        "interfaces": [
            {"ifname": "eth0", "enabled": true, "status": port},
            {"ifname": "ath0", "enabled": true, "status": port},
        ],
        "wireless": {
            "essid": "link-1", "mode": mode, "frequency": 5250, "channel": 50,
            "center1_freq": 5260, "chanbw": 40, "ieeemode": "11ACVHT40", "opmode": "11naht40",
            "security": "WPA2", "txpower": 24, "noisef": -87, "distance": 19300, "signal": -60,
            "ccq": 991, "txrate": "130", "rxrate": "117", "count": 1,
            "service": {"time": 20000, "link": 19900}, "sta": stations,
            "polling": {"fixed_frame": false, "ff_frame_dur": 5, "gps_sync": true, "flex_mode": 0,
                        "atpc_status": 2, "dl_capacity": 162500, "ul_capacity": 121600,
                        "quality": 97, "capacity": 82},
        },
    })
}

/// A station of it, with every field that `status.py` and `stations.py` read of one.
pub fn made_station() -> Value {
    json!({
        "mac": "02:00:00:00:00:02", "lastip": "192.0.2.1", "signal": -62, "distance": 19300,
        "uptime": 312,
        "noisefloor": -88, "tx_latency": 2, "dl_avg_linkscore": 95, "ul_avg_linkscore": 98,
        "stats": {"rx_bytes": 104857600, "tx_bytes": 31000000},
        "airmax": {"tx": {"cinr": 25, "usage": 7}, "rx": {"cinr": 27, "usage": 13},
                   "dl_capacity": 162500, "ul_capacity": 121600},
        "remote": {
            "hostname": "shed", "platform": "Rocket", "netrole": "router", "mode": "sta-ptmp",
            "version": "XC.qca955x.v8.7.23.40001.260102.0304", "time": "2026-12-01 10:00:01",
            "unms": {"status": 1}, "cpuload": 98, "totalram": 67108864, "freeram": 23000000,
            "uptime": 260100, "distance": 19300, "tx_bytes": 17500000000_i64, "rx_bytes": 999500,
            "noisefloor": -89, "signal": -61, "service": {"time": 260000, "link": 259000},
            "gps": {"fix": 1, "sats": 7, "dop": 3, "lat": 10.9, "lon": 20.5, "alt": "x"},
            "ethlist": [{"ifname": "eth0", "plugged": true, "duplex": false, "speed": 100,
                         "snr": [30, 30, 30, 30], "cable_len": 20}],
        },
    })
}

/// A configuration, a dict of texts, with its board and its web.
pub type Whole = (Value, Value, &'static str);

/// Whole configurations (E03-REQ-20.5, 20.9): the real one of airOS 8, anonymized, a bridge, and then
/// the simulator's of both webs, as bridge and as router, as access point and as station.
pub fn whole_configurations() -> Vec<Whole> {
    let script = r#"
import pathlib
import airos_simulator
from airos_tui.core.config import Config
from airos_tui.device.limits import parse_kv
def entries(text):
    cfg = Config(text)
    return {key: cfg.get(key) for key in cfg.keys()}
for version, mode, station in lines():
    if version:
        device = airos_simulator.Device(version, "made-up", "made-up", 1, 60, mode=mode,
                                        station=station)
        say([entries(airos_simulator.cfg_text(device.running)), airos_simulator.BOARD[version]])
    else:
        real = pathlib.Path(sys.argv[1], "tests/fixtures/real/airos8.7.14-nanostation5ac-sta.cfg")
        say([entries(real.read_text()), parse_kv(real.with_suffix(".board.info").read_text())])
"#;
    let mut devices = vec![json!([null, null, null])];
    for version in [8, 6] {
        for mode in ["bridge", "router"] {
            devices.extend([false, true].map(|station| json!([version, mode, station])));
        }
    }
    let answers = python(script, &devices).into_iter().zip(&devices);
    let whole = answers.map(|(answer, device)| {
        let web = if device[0] == 6 { "v6" } else { "v8" };
        (answer[0].clone(), answer[1].clone(), web)
    });
    let whole: Vec<Whole> = whole.collect();
    let sizes = whole.iter().map(|(cfg, ..)| cfg.as_object());
    assert!(
        sizes.map(|cfg| cfg.map_or(0, |cfg| cfg.len())).min() > Some(100),
        "configurations of too few keys to be whole"
    );
    whole
}
