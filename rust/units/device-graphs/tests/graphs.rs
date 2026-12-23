//! What gate does not see of `airos_tui/device/graphs.py`, against the repository's `python3 -I`
//! (AD-57): `ChartData`, `LinkGraphs` and `chart_lines`. Both programs get the same statuses, one
//! after another, and after each one their points, their stations in order and their lines are
//! compared (E03-REQ-23): random ones, long ones, those that start from a real one, and one with
//! each of its fields of another kind (E03-REQ-24). Also that these cases run every line that the
//! recording does not (E03-REQ-23.1), the constants (E03-REQ-19.3), and Python's `sum()`, by bits
//! (E03-REQ-09). The labels in Spanish are in `spanish.rs`. Every value that a test writes is made
//! up; the real status is the repository's, anonymized (E03-REQ-24.4).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use airos_tui_device_graphs::port::graphs::{
    CHART_ROWS, ChartData, GRAPH_POINTS, LinkGraphs, SERIES, chart_lines,
};
use airos_tui_device_graphs::port::sum::{Num, mean, sum};
use airos_tui_testing::{Rng, attempt, command, left_out, python, run, without_python};
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["a_capacity_past_128_bits_is_its_nearest_float"];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// Values as the bridge writes them: `given` reads its markers, and `number` writes them. Every NaN
/// is one object, as `json.loads` gives them: a dict finds it by its identity.
const MARKERS: &str = r#"
NAN = json.loads("NaN")

def given(v):
    if isinstance(v, list):
        return [given(x) for x in v]
    if isinstance(v, dict):
        if list(v) == ["$num"]:
            return NAN if v["$num"] == "NaN" else float(v["$num"])
        if list(v) == ["$int"]:
            return int(v["$int"])
        return {k: given(x) for k, x in v.items()}
    return v

def number(x):
    if isinstance(x, float) and (x != x or x in (float("inf"), float("-inf"))):
        return {"$num": "NaN" if x != x else "Infinity" if x > 0 else "-Infinity"}
    if isinstance(x, int) and not -2 ** 63 <= x < 2 ** 63:
        return {"$int": str(x)}
    return {"$num": "-0"} if isinstance(x, float) and str(x) == "-0.0" else x
"#;

/// Takes the lines of the module to watch (`missed`), and then, for each case, `[class, steps]`, what
/// each step leaves: the points of every chart, and its lines in the sizes that the step asks for. It
/// stops at a step that raises. A series is written as how many points it has and what follows its
/// first zeros. After the last case, which of those lines never ran, or null where `sys.monitoring`
/// is missing (before 3.12).
const CALLS: &str = r#"
from airos_tui.device import graphs

def watched(module, missed):
    if not hasattr(sys, "monitoring"):
        return None
    left, tool = set(), sys.monitoring
    for lines in missed.split(", "):
        first, _, last = lines.partition("-")
        left.update(range(int(first), int(last or first) + 1))
    def ran(code, line):
        if code.co_filename == module.__file__:
            left.discard(line)
        return tool.DISABLE
    tool.use_tool_id(tool.COVERAGE_ID, "live tests")
    tool.register_callback(tool.COVERAGE_ID, tool.events.LINE, ran)
    tool.set_events(tool.COVERAGE_ID, tool.events.LINE)
    return left

left = watched(graphs, next(lines()))

def series(points):
    zeros = next((i for i, x in enumerate(points) if x), len(points))
    return [len(points), [number(x) for x in points[zeros:]]]

def shown(chart, sizes):
    return [[series(chart.points[key]) for key in graphs.SERIES],
            [graphs.chart_lines(chart, width, average) for width, average in sizes]]

def chart_step(chart, step, sizes):
    for name, *args in given(step):
        getattr(chart, name)(*args)
    return shown(chart, sizes)

def link_step(link, status, sizes):
    link.feed(given(status))
    return [shown(link.local, sizes),
            [[number(mac), shown(chart, sizes)] for mac, chart in link.stations.items()]]

KINDS = {"ChartData": (graphs.ChartData, chart_step), "LinkGraphs": (graphs.LinkGraphs, link_step)}
for name, steps in lines():
    make, run = KINDS[name]
    it, out = make(), []
    for step, sizes in steps:
        out.append(attempt(lambda: run(it, step, sizes)))
        if out[-1][0] == "error":
            break
    say(out)
say(None if left is None else sorted(left))
"#;

/// A float as the bridge writes it.
fn number(x: f64) -> Value {
    match x {
        _ if x.is_nan() => json!({"$num": "NaN"}),
        f64::INFINITY => json!({"$num": "Infinity"}),
        f64::NEG_INFINITY => json!({"$num": "-Infinity"}),
        _ if x == 0.0 && x.is_sign_negative() => json!({"$num": "-0"}),
        _ => x.into(),
    }
}

/// A chart as `CALLS` writes the Python's.
fn shown(chart: &ChartData, sizes: &Value) -> Result<Value, String> {
    let series = |points: &Vec<f64>| {
        let zeros = points.iter().take_while(|&&x| x == 0.0).count();
        let rest: Vec<Value> = points[zeros..].iter().map(|&x| number(x)).collect();
        json!([points.len(), rest])
    };
    let points: Vec<Value> = chart.points.iter().map(series).collect();
    let mut drawn = Vec::new();
    for size in sizes.as_array().expect("sizes") {
        let width = size[0].as_u64().expect("a width");
        let average = size[1].as_bool().expect("a yes or no");
        drawn.push(chart_lines(chart, width.try_into().unwrap(), average)?);
    }
    Ok(json!([points, drawn]))
}

/// What the port leaves after each step of a case, up to one that fails.
fn answers(case: &Value) -> Vec<Value> {
    let (mut chart, mut link) = (ChartData::default(), LinkGraphs::default());
    let mut step = |step: &Value, sizes: &Value| {
        if case[0] == "LinkGraphs" {
            link.feed(step.as_object().expect("a status"))?;
            let mut stations = Vec::new();
            for (mac, chart) in &link.stations {
                stations.push(json!([mac, shown(chart, sizes)?]));
            }
            return Ok(json!([shown(&link.local, sizes)?, stations]));
        }
        for call in step.as_array().expect("calls") {
            match call[0].as_str().expect("a method") {
                "add_bytes" => {
                    let ms = call[3].as_f64().expect("milliseconds");
                    chart.add_bytes(&call[1], &call[2], ms)?;
                }
                "add_capacity" => chart.add_capacity(&call[1], &call[2])?,
                "add_latency" => chart.add_latency(&call[1])?,
                "tick" => chart.tick()?,
                other => panic!("{other} has no call here"),
            }
        }
        shown(&chart, sizes)
    };
    let mut out = Vec::new();
    for turn in case[1].as_array().expect("steps") {
        let answer = attempt(step(&turn[0], &turn[1]));
        let failed = answer[0] == "error";
        out.push(answer);
        if failed {
            break;
        }
    }
    out
}

/// The lines of the module that the recording does not run, as `record` writes them: `25-29, 33`.
fn missed() -> Value {
    let unit = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(unit.join("recorded-from.json")).expect("its fingerprint");
    let from: Value = serde_json::from_str(&text).expect("JSON");
    let files = from["coverage"]["files"].as_array().expect("files");
    let module = files.iter().find(|file| file["file"] == from["unit"]);
    module.expect("the module's lines")["missed"].clone()
}

/// Some cases with the Python's answers, and the lines that they left without running.
struct Live {
    cases: Vec<Value>,
    answers: Vec<Value>,
    left: Option<BTreeSet<i64>>,
}

impl Live {
    fn new(cases: Vec<Value>) -> Self {
        let inputs = [&[missed()], cases.as_slice()].concat();
        let script = format!("{MARKERS}{CALLS}");
        let mut answers = run(command(&script), &inputs).expect("what python3 answers");
        let left = answers.pop().expect("the lines that never ran");
        let left = left.as_array();
        assert_eq!(answers.len(), cases.len(), "an answer for each case");
        Self {
            left: left.map(|left| left.iter().map(|n| n.as_i64().expect("a line")).collect()),
            answers,
            cases,
        }
    }

    /// Compares each step with the port's. An error of both is the same whatever each one says, as
    /// the maintainer decided. How many cases went on to their end, and how many failed.
    fn same(&self) -> (usize, usize) {
        let (mut whole, mut failed) = (0, 0);
        for (case, python) in self.cases.iter().zip(&self.answers) {
            let (rust, python) = (answers(case), python.as_array().expect("the answers"));
            for (i, (rust, python)) in rust.iter().zip(python).enumerate() {
                let both_failed = rust[0] == "error" && python[0] == "error";
                assert!(
                    both_failed || rust == python,
                    "step {i} of {case}:\n{rust}\nis not\n{python}"
                );
            }
            assert_eq!(rust.len(), python.len(), "the steps of {case}");
            if rust.last().is_some_and(|last| last[0] == "error") {
                failed += 1;
            } else {
                whole += 1;
            }
        }
        (whole, failed)
    }
}

/// E03-REQ-23.2: the widths, each with `average` and without.
const WIDTHS: [u16; 5] = [1, 30, 40, 120, 200];

fn sizes() -> Vec<Value> {
    let sizes = WIDTHS.iter();
    sizes
        .flat_map(|width| [json!([width, false]), json!([width, true])])
        .collect()
}

/// A case of `class` that goes through `steps`: each one is drawn in a size, `first` and those that
/// follow it.
fn drawn(class: &str, steps: Vec<Value>, first: usize) -> Value {
    let every = sizes();
    let turn = |(i, step)| json!([step, [every[(first + i) % every.len()]]]);
    let steps: Vec<Value> = steps.into_iter().enumerate().map(turn).collect();
    json!([class, steps])
}

/// The same, with its last step in every size.
fn case(class: &str, steps: Vec<Value>) -> Value {
    let (mut case, last) = (drawn(class, steps, 0), sizes());
    let turn = case[1].as_array_mut().and_then(|steps| steps.last_mut());
    turn.expect("a step")[1] = last.into();
    case
}

/// Whether this Python's `sum()` compensates its floats, from 3.12 on.
static COMPENSATES: LazyLock<bool> = LazyLock::new(|| {
    python("next(lines())\nsay(sum([0.1] * 10) == 1.0)", &[json!(null)])[0] == true
});

/// `ChartData` alone: a counter from each of these values to each other (it wraps at 32 bits and at
/// 31, falls from exactly 2147483647 and from beside it, starts again from a small one and from over
/// 2^32, and changes at both sides of what tells one from another); and points of no sample, of one
/// and of several.
static CHARTS: LazyLock<Live> = LazyLock::new(|| {
    let ends: [i64; 14] = [
        0, 1, 100, 268435455, 268435456, 400000000, 2147483646, 2147483647, 2147483648, 2415919103,
        4294967000, 4294967295, 4294967296, 8589934597,
    ];
    let mut cases = Vec::new();
    for from in ends {
        let mut steps = vec![json!([["tick"]]), json!([["tick"]])];
        for to in ends {
            steps.push(json!([["add_bytes", from, to, 1000], ["tick"]]));
            steps.push(json!([["add_bytes", to, from, 500], ["tick"]]));
        }
        cases.push(case("ChartData", steps));
    }
    let mut rng = Rng(0x6ea9_0001);
    for _ in 0..150 {
        let steps = (0..4 + rng.below(8)).map(|_| {
            let mut calls = Vec::new();
            for _ in 0..rng.below(4) {
                let (rx, tx) = (counter(&mut rng, 0), counter(&mut rng, 0));
                let ms = [0, -5, 250, 1000, 1000, 1013][rng.below(6)];
                calls.push(json!(["add_bytes", rx, tx, ms]));
            }
            for _ in 0..rng.below(4) {
                let (rx, tx) = (capacity(&mut rng), capacity(&mut rng));
                calls.push(json!(["add_capacity", rx, tx]));
            }
            for _ in 0..rng.below(5) {
                calls.push(json!(["add_latency", latency(&mut rng)]));
            }
            calls.push(json!(["tick"]));
            Value::Array(calls)
        });
        let steps = steps.collect();
        cases.push(case("ChartData", steps));
    }
    Live::new(cases)
});

#[test]
fn a_chart_keeps_pythons_points_after_each_one() {
    let (whole, failed) = CHARTS.same();
    assert_eq!((whole, failed), (CHARTS.cases.len(), 0));
    // (each counter gives a rate in most pairs, with no other sample that hides it)
    let last = CHARTS.answers[3].as_array().unwrap().last().unwrap();
    assert!(last[1][0][0][1].as_array().unwrap().len() > 20, "{last}");
}

/// What a byte counter says after `last`: that it grew, that it stopped, or something from which or
/// to which it wraps or starts again.
fn counter(rng: &mut Rng, last: i64) -> i64 {
    let some = rng.below(3_000_000) as i64;
    match rng.below(14) {
        0 => 2147483647,
        1 => 2147483647 - some,
        2 => 4294967295 - some,
        3 => some,
        4 => 0,
        5 => 4294967296 + 1000 * some,
        6 => last,
        7 => 400_000_000 + some,
        _ => last + some,
    }
}

/// A capacity, in kbps.
fn capacity(rng: &mut Rng) -> Value {
    match rng.below(8) {
        0 => Value::Null,
        1 => 0.into(),
        2 => (rng.below(700_000) as f64 / 7.0).into(),
        _ => rng.below(700_000).into(),
    }
}

/// A latency, in ms: a whole one or, if this Python adds them as 3.15 does, one with decimals.
fn latency(rng: &mut Rng) -> Value {
    let some = rng.below(6000);
    match rng.below(6) {
        0 => Value::Null,
        1 | 2 => (some / 100).into(),
        _ if !*COMPENSATES => (some / 50).into(),
        3 => (some as f64 / 100.0).into(),
        4 => (some as f64 / 7.0).into(),
        _ => (some as f64 / 10.0).into(),
    }
}

const MACS: [&str; 4] = [
    "02:00:00:00:00:01",
    "02:00:00:00:00:02",
    "02:00:00:00:00:03",
    "02:00:00:00:00:04",
];

/// An antenna that somebody reads: its clock, and the last value of each counter.
struct Antenna {
    rng: Rng,
    uptime: i64,
    stamp: i64,
    counters: BTreeMap<String, i64>,
    interfaces: Vec<&'static str>,
    mode: Value,
}

impl Antenna {
    fn new(mut rng: Rng) -> Self {
        let interfaces = [
            &["eth0", "ath0", "br0"][..],
            &["ath0"],
            &["wlan0", "ath0"],
            &["eth0", "wlan0"],
            &["eth0", "br0"],
            &["eth0", "ath0", "wlan0"],
            &[],
        ];
        let mode = ["ap-ptp", "ap-ptmp", "sta-ptp", "sta-ptmp", "ap", ""];
        Self {
            uptime: rng.below(5000) as i64,
            stamp: rng.next() as i64 & 0xffff_ffff,
            counters: BTreeMap::new(),
            interfaces: interfaces[rng.below(interfaces.len())].to_vec(),
            mode: rng.pick(&mode).into(),
            rng,
        }
    }

    /// A second goes by; or the clock stops, goes back, jumps, gets to its end or starts again.
    fn wait(&mut self) {
        let end = 4294967296;
        self.uptime += 1;
        match self.rng.below(16) {
            0 => self.uptime -= 1,
            1 => (self.uptime, self.stamp) = (self.uptime - 1, self.stamp + 900),
            2 => self.stamp -= 500,
            3 => (self.uptime, self.stamp) = (3, 2500),
            4 => self.stamp = end - 1 - self.rng.below(600) as i64,
            5 => self.stamp += 10_000,
            6 => (self.uptime, self.stamp) = (self.uptime + 6, self.stamp + 7000),
            _ => self.stamp += 950 + self.rng.below(100) as i64,
        }
        self.stamp = self.stamp.rem_euclid(end);
    }

    fn counted(&mut self, name: String) -> Value {
        let last = self.counters.get(&name).copied();
        let last = last.unwrap_or_else(|| self.rng.below(1 << 33) as i64);
        let now = counter(&mut self.rng, last);
        self.counters.insert(name, now);
        now.into()
    }

    /// `fields`, each of them most times.
    fn some(&mut self, fields: Vec<(&str, Value)>) -> Value {
        let fields = fields.into_iter().filter(|_| self.rng.below(20) > 0);
        fields.map(|(key, value)| (key.to_owned(), value)).collect()
    }

    fn bytes(&mut self, of: &str) -> Value {
        let counters = vec![
            ("tx_bytes", self.counted(format!("{of} tx"))),
            ("rx_bytes", self.counted(format!("{of} rx"))),
        ];
        self.some(counters)
    }

    fn capacities(&mut self) -> Value {
        let capacities = vec![
            ("dl_capacity", capacity(&mut self.rng)),
            ("ul_capacity", capacity(&mut self.rng)),
        ];
        self.some(capacities)
    }

    fn status(&mut self) -> Value {
        self.wait();
        let mut interfaces = Vec::new();
        for name in self.interfaces.clone() {
            let status = self.bytes(name);
            interfaces.push(self.some(vec![("ifname", name.into()), ("status", status)]));
        }
        let mut stations = Vec::new();
        for _ in 0..self.rng.below(4) {
            let mac = self.rng.pick(&MACS);
            let station = vec![
                ("mac", mac.into()),
                ("tx_latency", latency(&mut self.rng)),
                ("stats", self.bytes(mac)),
                ("airmax", self.capacities()),
            ];
            stations.push(self.some(station));
        }
        let host = vec![
            ("uptime", self.uptime.into()),
            ("timestamp", self.stamp.into()),
        ];
        let wireless = vec![
            ("mode", self.mode.clone()),
            ("polling", self.capacities()),
            ("sta", stations.into()),
        ];
        let status = vec![
            ("host", self.some(host)),
            ("wireless", self.some(wireless)),
            ("interfaces", interfaces.into()),
        ];
        self.some(status)
    }
}

/// E03-REQ-24: random antennas; and one that is read 130 times (E03-REQ-24.2).
static RANDOM: LazyLock<Live> = LazyLock::new(|| {
    let mut cases = Vec::new();
    for seed in 1..=200 {
        let mut antenna = Antenna::new(Rng(0x6ea9_0000_0000 + seed * 7919));
        let steps = if seed <= 3 {
            130
        } else {
            4 + seed as usize % 12
        };
        let steps = (0..steps).map(|_| antenna.status()).collect();
        cases.push(case("LinkGraphs", steps));
    }
    Live::new(cases)
});

#[test]
fn random_antennas_give_pythons_graphs_after_each_read() {
    if !*COMPENSATES {
        left_out("the mean of latencies with decimals, which only Python 3.12 on compensates");
    }
    let (whole, failed) = RANDOM.same();
    assert_eq!((whole, failed), (RANDOM.cases.len(), 0));
    let count = |what: &dyn Fn(&Value) -> bool| {
        let steps = RANDOM.answers.iter().filter_map(Value::as_array).flatten();
        steps.filter(|step| what(&step[1])).count()
    };
    // (the stations of each step, and how many of its local points are not zeros)
    assert!(count(&|step| step[1].as_array().unwrap().len() > 2) > 300);
    let full = |step: &Value| step[0][0][0][1].as_array().unwrap().len() == GRAPH_POINTS;
    assert!(count(&full) > 5, "no chart loses its oldest points");
}

/// The repository's status of a real antenna, an access point in PtP.
fn real() -> Value {
    let file = "../../../tests/fixtures/real/airos8.7.25-litebeam5ac-ap-ptp.status.json";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Adds `n` to the number that a status has there.
fn add(status: &mut Value, pointer: &str, n: usize) {
    let value = status.pointer_mut(pointer).expect(pointer);
    *value = (value.as_u64().expect(pointer) + n as u64).into();
}

/// E03-REQ-24.1 and 24.2: the real status, read 130 times, a second after another.
static REAL: LazyLock<Live> = LazyLock::new(|| {
    let (mut status, mut rng) = (real(), Rng(0x6ea9_0003));
    let steps = (0..130).map(|_| {
        add(&mut status, "/host/uptime", 1);
        add(&mut status, "/host/timestamp", 990 + rng.below(20));
        for counter in [
            "/interfaces/1/status/rx_bytes",
            "/interfaces/1/status/tx_bytes",
            "/wireless/sta/0/stats/rx_bytes",
            "/wireless/sta/0/stats/tx_bytes",
        ] {
            add(&mut status, counter, rng.below(30_000_000));
        }
        status["wireless"]["sta"][0]["tx_latency"] = rng.below(9).into();
        status.clone()
    });
    Live::new(vec![case("LinkGraphs", steps.collect())])
});

#[test]
fn a_real_status_gives_pythons_graphs_after_each_of_130_reads() {
    assert_eq!(REAL.same(), (1, 0));
    let last = REAL.answers[0].as_array().unwrap().last().unwrap();
    let points = |chart: &Value| chart[0][0][1].as_array().unwrap().len();
    let (local, station) = (&last[1][0], &last[1][1][0][1]);
    assert_eq!(
        (points(local), points(station)),
        (GRAPH_POINTS, GRAPH_POINTS)
    );
}

/// Every place inside `value`, as a JSON pointer.
fn places(value: &Value) -> Vec<String> {
    let inner: Vec<(String, &Value)> = match value {
        Value::Array(items) => {
            let items = items.iter().enumerate();
            items.map(|(i, v)| (i.to_string(), v)).collect()
        }
        Value::Object(map) => map.iter().map(|(k, v)| (k.clone(), v)).collect(),
        _ => Vec::new(),
    };
    let mut out = Vec::new();
    for (key, value) in inner {
        out.extend(places(value).iter().map(|place| format!("/{key}{place}")));
        out.push(format!("/{key}"));
    }
    out
}

/// What a field may hold instead of what it should (E03-REQ-24.3), empty ones too, and the numbers
/// that Python's `json` also reads.
fn kinds() -> Vec<Value> {
    let kinds = json!([
        null, false, true, "", "7", " 7.5 ", "x", "ap", "ath0", 0, 7, -7, 2.5, 0.0, [], [7],
        ["x"], [[7]], [{}], {}, {"x": 7}, {"mac": 7}, {"$num": "NaN"}, {"$num": "Infinity"},
        {"$num": "-Infinity"}, {"$num": "-0"}, {"$int": "123456789012345678901234567890"}, "nan", "inf",
    ]);
    kinds.as_array().unwrap().clone()
}

/// A status that has all that `feed` reads, with two stations, `n` seconds after the first one.
fn whole(mode: &str, n: i64) -> Value {
    let bytes = |start: i64| json!({"rx_bytes": start + 90_000 * n, "tx_bytes": 7 + 50_000 * n});
    let station = |mac: &str, latency: f64| {
        json!({"mac": mac, "tx_latency": latency, "stats": bytes(4000),
               "airmax": {"dl_capacity": 153_900, "ul_capacity": 140_400}})
    };
    json!({
        "host": {"uptime": 60 + n, "timestamp": 70_000 + 1000 * n},
        "wireless": {
            "mode": mode, "polling": {"dl_capacity": 90_000, "ul_capacity": 80_000},
            "sta": [station(MACS[0], 3.5), station(MACS[1], 0.0)],
        },
        "interfaces": [{"ifname": "eth0", "status": bytes(1)}, {"ifname": "ath0", "status": bytes(5)}],
    })
}

/// E03-REQ-24.3: each field of a status, alone, of each kind and missing, in its third read, whose
/// point is the first that a chart shows; and a fourth, which counts from it.
static KINDS: LazyLock<Live> = LazyLock::new(|| {
    let mut cases = Vec::new();
    for (mode, inside) in [("ap-ptmp", "/"), ("sta-ptp", "/wireless/")] {
        let reads = [0, 1, 2, 3].map(|n| whole(mode, n));
        let places = places(&reads[2]).into_iter();
        for place in places.filter(|place| place.starts_with(inside)) {
            let mut changed = |third: Value| {
                let [first, second, _, fourth] = reads.clone();
                let steps = vec![first, second, third, fourth];
                cases.push(drawn("LinkGraphs", steps, cases.len()));
            };
            for kind in kinds() {
                let mut third = reads[2].clone();
                *third.pointer_mut(&place).unwrap() = kind;
                changed(third);
            }
            let (parent, key) = place.rsplit_once('/').unwrap();
            let mut third = reads[2].clone();
            if let Some(map) = third.pointer_mut(parent).and_then(Value::as_object_mut) {
                map.shift_remove(key);
                changed(third);
            }
        }
    }
    Live::new(cases)
});

#[test]
fn a_field_of_another_kind_fails_where_pythons_does() {
    let (whole, failed) = KINDS.same();
    assert!(whole > 500 && failed > 300, "{whole} read, {failed} not");
}

/// A MAC is any key of a dict: 1, 1.0 and `True` are one, each NaN too, and `"1"` is another. A list
/// is none.
static KEYS: LazyLock<Live> = LazyLock::new(|| {
    let macs = keys();
    let status = |n: i64, macs: &[Value]| {
        let mut status = whole("ap-ptmp", n);
        let station = status["wireless"]["sta"][0].clone();
        let stations = macs.iter().map(|mac| {
            let mut station = station.clone();
            station["mac"] = mac.clone();
            station
        });
        status["wireless"]["sta"] = stations.collect();
        status
    };
    let mut cases = vec![case(
        "LinkGraphs",
        (0..4).map(|n| status(n, &macs)).collect(),
    )];
    for first in &macs {
        for second in &macs {
            let steps = [first, second, first, second].into_iter().zip(0..);
            let steps = steps.map(|(mac, n)| status(n, std::slice::from_ref(mac)));
            cases.push(drawn("LinkGraphs", steps.collect(), cases.len()));
        }
    }
    Live::new(cases)
});

fn keys() -> Vec<Value> {
    let keys = json!([
        "1", 1, 1.0, true, 2, 2.5, "2.5", -1, 1e17, 100_000_000_000_000_000_i64, 9007199254740993_i64,
        9007199254740992.0, {"$int": "100000000000000000000"}, 1e20, "x", "ñ", {"$num": "Infinity"},
        {"$num": "NaN"},
    ]);
    keys.as_array().unwrap().clone()
}

#[test]
fn a_station_has_its_chart_whatever_its_mac_is() {
    assert_eq!(KEYS.same(), (KEYS.cases.len(), 0));
    let script = format!(
        "{MARKERS}{}",
        r#"
from airos_tui.device.graphs import LinkGraphs
for macs, asked in lines():
    link = LinkGraphs()
    link.feed({"wireless": {"sta": [{"mac": given(mac)} for mac in macs]}})
    charts = list(link.stations.values())
    say([charts.index(link.stations[mac]) if mac in link.stations else None
         for mac in map(given, asked)])
"#
    );
    // (every other one, so that some are not there)
    let some: Vec<Value> = keys().into_iter().step_by(2).collect();
    let answer = python(&script, &[json!([some, keys()])]).remove(0);
    let stations: Vec<Value> = some.iter().map(|mac| json!({ "mac": mac })).collect();
    let mut link = LinkGraphs::default();
    let status = json!({"wireless": {"sta": stations}});
    link.feed(status.as_object().unwrap()).unwrap();
    let index = |mac: &Value| {
        let found = link.station(mac)?;
        (link.stations.iter()).position(|(_, chart)| std::ptr::eq(chart, found))
    };
    let rust: Vec<Option<usize>> = keys().iter().map(index).collect();
    assert_eq!(json!(rust), answer);
}

/// What the live cases leave out, as the port may answer another thing than Python there
/// (`docs/design.md`): a capacity past 128 bits gives the point of its nearest float.
#[test]
fn a_capacity_past_128_bits_is_its_nearest_float() {
    let digits = "1234567890".repeat(4);
    let points = |capacity: Value| {
        let mut chart = ChartData::default();
        for _ in 0..4 {
            chart.add_capacity(&capacity, &capacity).unwrap();
            chart.tick().unwrap();
        }
        chart.points
    };
    let nearest: f64 = digits.parse().unwrap();
    let int = points(json!({ "$int": digits }));
    assert_eq!(int, points(nearest.into()));
    assert!(int[2].last().is_some_and(|&point| point > 1e42), "{int:?}");
}

/// E03-REQ-23.1: every line of the module that the recording does not run.
#[test]
fn the_cases_run_every_line_that_gate_does_not_see() {
    let live = [&CHARTS, &RANDOM, &REAL, &KINDS, &KEYS].map(|live| live.left.clone());
    let left = live.into_iter().reduce(|all, some| {
        let (all, some) = (all?, some?);
        Some(all.intersection(&some).copied().collect())
    });
    match left.flatten() {
        Some(left) => assert_eq!(left, BTreeSet::new(), "lines of graphs.py that never ran"),
        None => left_out("the lines that the cases run, which only Python 3.12 on can count"),
    }
}

/// E03-REQ-19.3: by name and in order, with what the functions of `CHART_ROWS` write. A name in
/// capitals that `__all__` gains, or loses, fails here.
#[test]
fn the_public_constants_are_pythons() {
    let script = r#"
from airos_tui.device import graphs
numbers = next(lines())
say([[name, getattr(graphs, name)] for name in graphs.__all__
     if name == name.upper() and name != "CHART_ROWS"])
say([[label, key, [write(x) for x in numbers]] for label, key, write in graphs.CHART_ROWS])
"#;
    let numbers = [0.0, 2.04, 9.96, 10.5, 999.4, 1500.0, 15_000.0, 2e6, 153.9e6];
    let answers = run(command(script), &[json!(numbers)]).expect("what python3 answers");
    let rows = CHART_ROWS.map(|(label, series, write)| {
        let written: Vec<String> = numbers.iter().map(|&x| write(x).unwrap()).collect();
        json!([label, SERIES[series], written])
    });
    let constants = json!([["GRAPH_POINTS", GRAPH_POINTS], ["SERIES", SERIES]]);
    assert_eq!(answers, [constants, json!(rows)]);
}

/// E03-REQ-09: `sum()` of ints, floats and bools, and the mean with it, by their bits.
#[test]
fn sums_and_means_are_pythons() {
    let script = format!(
        "{MARKERS}{}",
        r#"
import struct
from airos_tui.device.graphs import _mean
def bits(x):
    return struct.unpack(">q", struct.pack(">d", x))[0]
say(list(sys.version_info[:2]))
for items in lines():
    items = given(items)
    total = sum(items)
    say([str(total) if isinstance(total, int) else bits(total), bits(_mean(items))])
"#
    );
    let mut rng = Rng(0x5e4d_0001);
    let mut item = |huge: bool| -> Value {
        let share = rng.below(1 << 30) as f64 / f64::from(1 << 30);
        match rng.below(if huge { 12 } else { 7 }) {
            0 => rng.below(200).into(),
            1 => ((share * 5000.0).round() / 100.0).into(),
            2 => ((share * 600.0).round() / 10.0).into(),
            3 => (share * [1.0, 10.0, 1e3, 1e17][rng.below(4)]).into(),
            4 => (rng.below(1_000_000) * 1000).into(),
            5 => (rng.below(2) == 0).into(),
            6 => (-share * 1e16).into(),
            7 | 8 => (rng.next() as i64 >> rng.below(3)).into(),
            9 => (share * 1e300).into(),
            10 => (-share).into(),
            _ => json!({"$num": rng.pick(&["Infinity", "-Infinity", "NaN", "-0"])}),
        }
    };
    let mut lists = vec![json!([]), json!([true]), json!([0.1, true, 0.2])];
    for i in 0..20_000 {
        lists.push((0..1 + i % 9).map(|_| item(i % 2 == 0)).collect());
    }
    let mut answers = run(command(&script), &lists).expect("what python3 answers");
    let version = answers.remove(0);
    assert_eq!(answers.len(), lists.len(), "an answer for each list");
    let mut different = Vec::new();
    for (list, python) in lists.iter().zip(&answers) {
        let items = list.as_array().unwrap().iter().map(Num::of);
        let items: Vec<Num> = items.collect::<Result<_, _>>().unwrap();
        let bits = |x: f64| x.to_bits() as i64;
        let total = match sum(&items) {
            Num::Int(n) => json!(n.to_string()),
            Num::Float(x) => json!(bits(x)),
            Num::Bool(_) => panic!("a sum is no bool"),
        };
        // (NaN is one, whatever its bits)
        let nan = |bits: &Value| {
            bits.as_i64()
                .is_some_and(|n| f64::from_bits(n as u64).is_nan())
        };
        let same = |a: &Value, b: &Value| a == b || (nan(a) && nan(b));
        if !same(&total, &python[0]) || !same(&json!(bits(mean(&items))), &python[1]) {
            different.push(format!("{list}: {total}, not {python}"));
        }
    }
    let old = (version[0].as_u64(), version[1].as_u64()) < (Some(3), Some(15));
    if old && !different.is_empty() {
        left_out("the sums of a Python before 3.15, which adds in another way");
    } else {
        assert_eq!(different, [""; 0]);
    }
}
