//! What gate does not see of `airos_tui/device/airview.py`, against the repository's `python3 -I`
//! (AD-57): `AirviewData`, `AirviewSession` and the five functions that take one. Both programs go
//! through the same steps, reads of the spectrum and views drawn, and after each one the state and
//! the text are compared (E03-REQ-23): random ones, long ones, those that start from a real capture,
//! those of a dialog that fails, and one with each of its fields of another kind (E03-REQ-24). Also
//! the hours of the noise in six zones (E03-REQ-23.4), that these cases run every line that the
//! recording does not (E03-REQ-23.1), the constants (E03-REQ-19.3), and the helpers of Python
//! (E03-REQ-09). The texts in Spanish are in `spanish.rs`. Every value that a test writes is made up;
//! the real capture is the repository's, anonymized (E03-REQ-24.4).

use std::collections::BTreeSet;
use std::sync::LazyLock;
use std::time::Instant;

use airos_tui_device_airview::port::data::{
    AirviewData, CDF_FLOOR, CDF_LEVELS, NOISE_NAMES, NOISE_SERIES, Read, WATERFALL_ROWS,
};
use airos_tui_device_airview::port::num::Num;
use airos_tui_device_airview::port::session::{
    AIRVIEW_IDLE, AIRVIEW_READ, AIRVIEW_RUNNING, AIRVIEW_STATUS_EVERY, AIRVIEW_VIEWS,
    AirviewSession, airview_text, management_radio_text,
};
use airos_tui_device_airview::port::views::{
    INSTANT_GLYPH, LocalTime, POWER_GLYPHS, POWER_STEPS, PROB_GLYPHS, PROB_TICKS, WAVEFORM_BOTTOM,
    bisect_right, noise_lines, waterfall_lines, waveform_lines, whole_minute,
};
use airos_tui_device_system::port::device::PROVMODE_DISABLED;
use airos_tui_testing::{Rng, attempt, command, left_out, python, run, without_python};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::{Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    let offline = ["what_the_live_cases_avoid_is_what_the_port_says"];
    without_python("no_live_test_here_passes_without_python", &offline);
}

/// Values as the bridge writes them: `given` reads its markers, and `number` writes them.
const MARKERS: &str = r#"
def given(v):
    if isinstance(v, list):
        return [given(x) for x in v]
    if isinstance(v, dict):
        if list(v) == ["$num"]:
            return float(v["$num"])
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

/// Takes the lines of the module to watch (`missed`), and then, for each case, `[zone, status,
/// steps]`, what each step gives and leaves. It stops at a step that raises. After the last case,
/// which of those lines never ran, with their text, or null where `sys.monitoring` is missing (before
/// 3.12).
const CALLS: &str = r#"
import linecache, os, time
from airos_tui.core.errors import AirOSError
from airos_tui.device import airview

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

left = watched(airview, next(lines()))

def back(v):
    if isinstance(v, list):
        return [back(x) for x in v]
    return {k: back(x) for k, x in v.items()} if isinstance(v, dict) else number(v)

def floats(rows):
    """Numbers alone, as the views read them."""
    return [[number(float(v)) if isinstance(v, (int, float)) else number(float("nan"))
             for v in row] for row in rows]

def ends(rows):
    return rows if not rows or len(rows[-1]) < 99 else [rows[0], rows[-1]]

def model_state(m):
    step = m.freq_delta()
    return [m.data is not None, floats(m.levels), floats([m.latest]), floats(m.instant),
            len(m.waterfall), floats(ends(m.waterfall)), m.anze_interval,
            None if step is None else number(float(step)), [[i, number(f)] for i, f in m.labels()],
            m.waveform_top(), floats(m.noise_rows())]

def state(s):
    return [back(s.status), s.blocked, s.error, s.interval, model_state(s.model)]

class Device:
    """The antenna: what each step says that it answers."""
    def status(self):
        self.asked = True
        return self.answer(self.now_status)
    def airview_data(self):
        return self.answer(self.now_read)
    def answer(self, told):
        if "error" in told:
            raise AirOSError(told["error"])
        return given(told["ok"])

def step(s, now, status, read):
    dev = s.dev
    dev.now, dev.now_status, dev.now_read, dev.asked = now, status, read, False
    s.step()
    return [dev.asked, state(s)]

def feed(s, read):
    read = given(read)
    new = s.model.is_updated(read)
    s.model.add_data(read)
    s.model.calculate()
    return [new, state(s)]

def draw(s, view, width, height, now):
    return [airview.airview_text(s, view, width, height, now), s.model.anze_interval]

def alone(s, view, width, height, now):
    if view == "waveform":
        return airview.waveform_lines(s.model, width, height)
    if view == "waterfall":
        return airview.waterfall_lines(s.model, width, height)
    s.model.anze_interval = int(view[5:])
    return airview.noise_lines(s.model, width, height, now)

TURNS = {"step": step, "feed": feed, "draw": draw, "alone": alone}
for zone, status, steps in lines():
    os.environ["TZ"] = zone
    time.tzset()
    dev, out = Device(), []
    session = airview.AirviewSession(dev, lambda: dev.now, given(status))
    for name, *args in steps:
        out.append(attempt(lambda: TURNS[name](session, *args)))
        if out[-1][0] == "error":
            break
    say(out)
say(None if left is None else
    [linecache.getline(airview.__file__, n).strip() for n in sorted(left)])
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

fn floats<'a>(rows: impl IntoIterator<Item = &'a [f64]>) -> Value {
    let row = |row: &[f64]| row.iter().map(|&x| number(x)).collect::<Value>();
    rows.into_iter().map(row).collect()
}

/// A model as `CALLS` writes the Python's.
fn model_state(m: &AirviewData) -> Value {
    let levels = m.levels.as_ref();
    let levels = levels.map_or(json!([]), |of| floats((0..CDF_LEVELS).map(|k| of.level(k))));
    let rows: Vec<&[f64]> = m.waterfall.iter().map(Vec::as_slice).collect();
    let rows = match rows.as_slice() {
        [first, .., last] if last.len() >= 99 => floats([*first, *last]),
        // (the same row twice, as Python's `rows[0]` and `rows[-1]`)
        [only] if only.len() >= 99 => floats([*only, *only]),
        _ => floats(rows),
    };
    let label = |&(i, freq): &(usize, Num)| match freq {
        Num::Int(_) => json!([i, Value::from(freq)]),
        Num::Float(x) => json!([i, number(x)]),
    };
    json!([
        m.data.is_some(),
        levels,
        floats([m.latest.as_slice()]),
        floats(m.instant.iter().map(Vec::as_slice)),
        m.waterfall.len(),
        rows,
        m.anze_interval,
        m.freq_delta().map(|step| number(step.float())),
        m.labels().iter().map(label).collect::<Value>(),
        m.waveform_top(),
        floats(m.noise_rows().iter().map(Vec::as_slice)),
    ])
}

fn state(s: &AirviewSession) -> Value {
    json!([
        s.status,
        s.blocked,
        s.error,
        s.interval,
        model_state(&s.model)
    ])
}

fn size(v: &Value) -> usize {
    v.as_u64().expect("a size").try_into().expect("a size")
}

/// What a step gives and leaves, as the function of its name in `CALLS`.
fn turn(s: &mut AirviewSession, step: &Value, local: LocalTime) -> Result<Value, String> {
    let name = step[0].as_str().expect("a step");
    if name == "step" {
        let now = step[1].as_f64().expect("a time");
        let asked = s.wants_status(now);
        if asked {
            let status = step[2]
                .get("ok")
                .map(|status| status.as_object().expect("a status"));
            s.give_status(now, status.cloned());
        }
        let error = || step[3]["error"].as_str().expect("an error").to_owned();
        s.give_read(step[3].get("ok").ok_or_else(error))?;
        return Ok(json!([asked, state(s)]));
    }
    if name == "feed" {
        let read = Read::new(&step[1])?.expect("a usable read");
        let new = s.model.is_updated(&read);
        s.model.add_data(read);
        s.model.calculate()?;
        return Ok(json!([new, state(s)]));
    }
    let view = step[1].as_str().expect("a view");
    let (width, height) = (size(&step[2]), size(&step[3]));
    let now = step[4].as_f64().expect("a time");
    if name == "draw" {
        let text = airview_text(s, view, width, height, now, local)?;
        return Ok(json!([text, s.model.anze_interval]));
    }
    assert_eq!(name, "alone");
    Ok(match view {
        "waveform" => json!(waveform_lines(&mut s.model, width, height)?),
        "waterfall" => json!(waterfall_lines(&s.model, width, height)?),
        _ => {
            s.model.anze_interval = if view == "noise60" { 60 } else { 3600 };
            json!(noise_lines(&s.model, width, height, now, local)?)
        }
    })
}

/// The hour and the minute there, as a caller of the port gives them (E03-REQ-26.4).
fn clock(zone: &str) -> impl Fn(i64) -> Result<(u8, u8), String> + use<> {
    let zone = TimeZone::get(zone).expect("its hours");
    move |second| {
        let time = Timestamp::from_second(second).map_err(|error| error.to_string())?;
        let time = zone.to_datetime(time);
        Ok((time.hour().unsigned_abs(), time.minute().unsigned_abs()))
    }
}

/// What the port gives and leaves after each step of a case, up to one that fails.
fn answers(case: &Value) -> Vec<Value> {
    let local = clock(case[0].as_str().expect("a zone"));
    let mut session = AirviewSession::new(case[1].as_object().expect("a status").clone());
    let mut out = Vec::new();
    for step in case[2].as_array().expect("steps") {
        let answer = attempt(turn(&mut session, step, &local));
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
    left: Option<BTreeSet<String>>,
}

impl Live {
    fn new(cases: Vec<Value>) -> Self {
        let inputs = [&[missed()], cases.as_slice()].concat();
        let script = format!("{MARKERS}{CALLS}");
        let mut answers = run(command(&script), &inputs).expect("what python3 answers");
        let left = answers.pop().expect("the lines that never ran");
        let line = |line: &Value| line.as_str().expect("a line").to_owned();
        assert_eq!(answers.len(), cases.len(), "an answer for each case");
        Self {
            left: left.as_array().map(|left| left.iter().map(line).collect()),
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

    /// Every answer to a step of that name.
    fn after(&self, name: &str) -> impl Iterator<Item = &Value> {
        let cases = self.cases.iter().zip(&self.answers);
        let each = cases.flat_map(|(case, answers)| {
            let steps = case[2].as_array().expect("steps").iter();
            steps.zip(answers.as_array().expect("the answers"))
        });
        each.filter(move |(step, _)| step[0] == name)
            .map(|(_, answer)| &answer[1])
    }
}

/// E03-REQ-23.2: the sizes of a view, and a time.
const WIDTHS: [usize; 8] = [10, 24, 71, 72, 80, 81, 100, 210];
const HEIGHTS: [usize; 3] = [4, 12, 60];
const NOW: f64 = 1_789_000_123.75;

fn draw(view: &str, width: usize, height: usize) -> Value {
    json!(["draw", view, width, height, NOW])
}

/// Each view in every size.
fn every_view() -> Vec<Value> {
    let mut out = Vec::new();
    for view in AIRVIEW_VIEWS {
        for width in WIDTHS {
            out.extend(HEIGHTS.map(|height| draw(view, width, height)));
        }
    }
    out
}

/// A case of `steps` in UTC, whose first status is the one of an airView that runs.
fn case(steps: Vec<Value>) -> Value {
    json!(["UTC", running(), steps])
}

fn running() -> Value {
    status(2, PROVMODE_DISABLED)
}

/// A spectrum that somebody reads.
struct Spectrum {
    rng: Rng,
    points: i64,
    powers: usize,
    reads: usize,
}

impl Spectrum {
    fn new(mut rng: Rng) -> Self {
        let points = [-3, 0, 1, 2, 3, 4, 7, 12, 30, 30, 65, 130][rng.below(12)];
        let powers = [0, 1, 6, 40, 64, 80, 80][rng.below(7)];
        Self {
            rng,
            points,
            powers,
            reads: 0,
        }
    }

    /// As many as the grid has or, sometimes, some less or some more.
    fn size(&mut self) -> usize {
        let size = usize::try_from(self.points).unwrap_or(0);
        match self.rng.below(10) {
            0 => size.saturating_sub(1 + self.rng.below(3)),
            1 => size + 1 + self.rng.below(4),
            _ => size,
        }
    }

    fn labels(&mut self) -> Value {
        let (size, first) = (self.size(), 50_956_250 + 12_500 * self.rng.below(9));
        let (kind, step) = (
            self.rng.below(9),
            [12_500, 50_000, 200_000][self.rng.below(3)],
        );
        let jump = self.rng.below(size.max(1));
        let label = |i: usize| match kind {
            // a jump, and two steps as common as each other
            0 | 1 => json!(first + step * i + if i >= jump { 2_000_000 } else { 0 }),
            2 => json!(first + step * (i / 2) * 3 + step * (i % 2)),
            // numbers with decimals, one alone and all of them
            3 => json!((first + step * i) as f64 + if i == jump { 0.0 } else { 0.5 }),
            // out of order, the last one first, and all the same
            4 => json!(first + step * (i * 7 % 11)),
            5 => json!(first + step * (size - i)),
            6 => json!(first),
            _ => json!(first + step * i),
        };
        (0..size).map(label).collect()
    }

    /// Raw powers, a step of the histogram each, with one of another kind at times.
    fn raw(&mut self, size: usize) -> Value {
        let power = |rng: &mut Rng| match rng.below(60) {
            0 => json!(null),
            1 => json!("7"),
            2 => json!(true),
            3 => json!(-4),
            _ => json!(rng.below(45)),
        };
        (0..size).map(|_| power(&mut self.rng)).collect()
    }

    fn noise(&mut self) -> Value {
        let rows = [0, 1, 4, 5, 6, 15, 16, 24, 30][self.rng.below(9)];
        let row = |spectrum: &mut Self| {
            let size = spectrum.size();
            match spectrum.rng.below(6) {
                0 => json!(vec![0; size]),
                1 => [json!(null), json!([]), json!("x")][spectrum.rng.below(3)].clone(),
                _ => spectrum.raw(size),
            }
        };
        (0..rows).map(|_| row(self)).collect()
    }

    /// The histogram, power by power, and the samples of each frequency.
    fn heard(&mut self) -> (Value, Value) {
        let size = self.size();
        let mut rows = vec![vec![0; size]; self.powers];
        let (top, mut totals) = (1 + self.rng.below(self.powers.max(1)), vec![0; size]);
        for (f, total) in totals.iter_mut().enumerate() {
            for _ in 0..self.rng.below(9) {
                let (power, times) = (self.rng.below(top), self.rng.below(200));
                if let Some(row) = rows.get_mut(power) {
                    row[f] += times;
                    *total += times;
                }
            }
        }
        let rows = match self.rng.below(10) {
            0 => json!([]),
            1 => json!(rows[..self.rng.below(rows.len() + 1)]),
            _ => json!(rows),
        };
        totals.truncate(self.size());
        (rows, json!(totals))
    }

    fn read(&mut self) -> Value {
        self.reads += 1;
        if self.reads > 1 && self.rng.below(8) == 0 {
            // (the grid changes)
            self.points = [3, 12, 40][self.rng.below(3)];
        }
        let (histogram, totals) = self.heard();
        let (size, frames) = (self.size(), [8, 8, 3, 1, 0][self.rng.below(5)]);
        let latest = self.raw(size);
        let frames: Value = (0..frames)
            .map(|_| {
                let size = self.size();
                self.raw(size)
            })
            .collect();
        let mut read = json!({
            "stFreqGridNumPts": self.points,
            "stPowrMin": if self.rng.below(5) == 0 { json!(-110.5) } else { json!(-125) },
            "stPowrDel": if self.rng.below(5) == 0 { json!(1.5) } else { json!(2) },
            "stPowrNum": self.powers, "stFreqGridLabels": self.labels(), "pwrHistogram": histogram,
            "totalSamples": totals, "latestPower": latest, "instantPower": frames,
        });
        for (_, name) in NOISE_SERIES {
            if self.rng.below(5) > 0 {
                read[name] = self.noise();
            }
        }
        read
    }
}

/// A view that somebody looks at, of any size.
fn look(rng: &mut Rng) -> Value {
    let (view, now) = (
        rng.pick(&AIRVIEW_VIEWS),
        NOW + rng.below(90_000) as f64 / 7.0,
    );
    if rng.below(3) == 0 {
        return json!(["alone", view, 1 + rng.below(60), 1 + rng.below(30), now]);
    }
    let (width, height) = (WIDTHS[rng.below(8)], HEIGHTS[rng.below(3)]);
    json!(["draw", view, width, height, now])
}

/// E03-REQ-24: random spectra, read by the model alone, the views drawn none, one and several times
/// after each read; some reads are given again.
static MODELS: LazyLock<Live> = LazyLock::new(|| {
    let mut cases = Vec::new();
    for seed in 1..=260 {
        let mut spectrum = Spectrum::new(Rng(0xa12_7e30_0000 + seed * 7919));
        let mut steps = Vec::new();
        for n in 0..3 + seed % 5 {
            let read = spectrum.read();
            // (the first read three times)
            for _ in 0..[3, 1][usize::from(n > 0)] {
                steps.push(json!(["feed", read]));
                for _ in 0..[0, 1, 4][spectrum.rng.below(3)] {
                    steps.push(look(&mut spectrum.rng));
                }
            }
        }
        if seed % 20 == 0 {
            steps.extend(every_view());
        }
        cases.push(case(steps));
    }
    Live::new(cases)
});

#[test]
fn random_spectra_give_pythons_model_and_views() {
    assert_eq!(MODELS.same(), (MODELS.cases.len(), 0));
    // (each top of its scale comes, and the second read of the same is not new)
    let tops: BTreeSet<i64> = MODELS
        .after("feed")
        .filter_map(|state| state[1][4][9].as_i64())
        .collect();
    assert_eq!(tops, BTreeSet::from([-100, -60, -20, 20]));
    assert!(MODELS.after("feed").any(|state| state[0] == false));
    // (E03-REQ-09: a frequency that is longer than its place makes its row longer than the axis)
    let longer = |lines: &Value| {
        let [.., axis, ticks] = lines.as_array()?.as_slice() else {
            return None;
        };
        let ticks = ticks.as_str()?.strip_suffix(" MHz")?;
        Some(ticks.chars().count() > axis.as_str()?.chars().count())
    };
    assert!(
        MODELS
            .after("alone")
            .any(|lines| longer(lines) == Some(true))
    );
}

/// The repository's capture of a real antenna. The Python reads it: no unit reads gzip.
static CAPTURE: LazyLock<Value> = LazyLock::new(|| {
    let script = r#"
import gzip
file = "/tests/fixtures/real/airos8.7.14-nanostation5ac-airviewdata.json.gz"
next(lines())
say(json.loads(gzip.open(sys.argv[1] + file).read()))
"#;
    python(script, &[json!(null)]).remove(0)
});

/// E03-REQ-24.1 and 24.2: the real capture, and 30 new reads after it, each with a view; the last one
/// with every view in every size.
static REAL: LazyLock<Live> = LazyLock::new(|| {
    let (mut read, mut rng) = (CAPTURE.clone(), Rng(0xa12_7e31));
    let mut steps = Vec::new();
    for n in 0..=30 {
        let now = 50.0 + 0.8 * f64::from(n);
        steps.push(json!(["step", now, {"ok": running()}, {"ok": read}]));
        steps.push(draw(rng.pick(&AIRVIEW_VIEWS), 100, 30));
        for name in ["totalSamples", "latestPower"] {
            for value in read[name].as_array_mut().expect("a list") {
                *value = (value.as_u64().expect("a number") + rng.below(3) as u64).into();
            }
        }
        for row in read["pwrHistogram"].as_array_mut().expect("a list") {
            let value = &mut row[rng.below(648)];
            *value = (value.as_u64().expect("a number") + rng.below(400) as u64).into();
        }
    }
    steps.extend(every_view());
    Live::new(vec![case(steps)])
});

#[test]
fn a_real_capture_gives_pythons_model_and_views_after_each_of_31_reads() {
    assert_eq!(REAL.same(), (1, 0));
    let rows: Vec<u64> = (REAL.after("step"))
        .map(|state| state[1][4][4].as_u64().expect("its waterfall's rows"))
        .collect();
    assert_eq!((rows[0], rows[22], rows[23], rows[30]), (1, 23, 24, 24));
}

/// A read that is usable, small, whose totals grow with `n`.
fn small(n: i64) -> Value {
    let row = |k: i64| json!([10 * k + n, 7 * k, 40 + k]);
    json!({
        "stFreqGridNumPts": 3, "stPowrMin": -125, "stPowrDel": 2, "stPowrNum": 3,
        "stFreqGridLabels": [50_956_250, 50_968_750, 52_981_250],
        "pwrHistogram": [row(3), row(2), row(1)], "totalSamples": [60 + 3 * n, 42, 126],
        "latestPower": [5, 12, 30], "instantPower": [[4, 9, 28], [6, 15, 22]],
        "mediumAnze": [[5, 11, 26], [0, 0, 0], [15, 19, 22]], "latestAnze": [[3, 20, 30]],
    })
}

/// `small(2)`, with `sample` after its totals.
fn one_more_sample(sample: Value) -> Value {
    let mut read = small(2);
    let totals = read["totalSamples"].as_array_mut().expect("a list");
    totals.push(sample);
    read
}

fn ok(value: &Value) -> Value {
    json!({ "ok": value })
}

fn error(text: &str) -> Value {
    json!({ "error": text })
}

/// What a status says of its airView and of its management radio.
fn status(airview: i64, radio: i64) -> Value {
    json!({"services": {"airview": airview}, "provmode": {"status": radio, "timeout": 125}})
}

/// The four views after a step.
fn four_views(steps: &mut Vec<Value>) {
    steps.extend(AIRVIEW_VIEWS.map(|view| draw(view, 80, 12)));
}

/// E03-REQ-25: a dialog, step by step: what fails, alone and together, the management radio, airView
/// turned off, no status, a read that is not usable, nothing new, and no row of the noise.
static DIALOGS: LazyLock<Live> = LazyLock::new(|| {
    let (on, off, radio) = (running(), status(0, PROVMODE_DISABLED), status(3, 1));
    let mut no_noise = small(8);
    no_noise["mediumAnze"] = json!([[0, 0, 0]]);
    no_noise["latestAnze"] = json!(null);
    let failed = error("HTTP 500");
    let scripts: Vec<Vec<(Value, Value)>> = vec![
        // each fails alone, and both together, before the first data and after them
        vec![
            (failed.clone(), failed.clone()),
            (failed.clone(), ok(&small(1))),
            (ok(&on), failed.clone()),
            (failed.clone(), error("")),
            (ok(&on), ok(&small(2))),
        ],
        // the management radio on, with its error and with an answer, and off again
        vec![
            (ok(&on), ok(&small(1))),
            (ok(&radio), failed.clone()),
            (ok(&radio), ok(&no_noise)),
            (ok(&on), failed.clone()),
            (ok(&on), ok(&small(3))),
        ],
        // a read that fails just after the radio goes off: its message stays, over the error
        vec![
            (ok(&radio), failed.clone()),
            (ok(&on), failed.clone()),
            (ok(&on), failed.clone()),
            (ok(&on), ok(&no_noise)),
        ],
        // airView turned off, with an answer and with an error, and on again
        vec![
            (ok(&on), ok(&small(1))),
            (ok(&off), ok(&small(2))),
            (ok(&off), failed.clone()),
            (failed.clone(), ok(&small(3))),
            (ok(&on), ok(&small(4))),
        ],
        // no status: it is not known whether it is on
        vec![
            (ok(&json!({})), ok(&small(1))),
            (ok(&json!({})), failed.clone()),
            (ok(&json!({"services": {}})), ok(&small(2))),
        ],
        // a read that is not usable, and then nothing new, and a failure just after it
        vec![
            (ok(&on), ok(&json!({}))),
            (ok(&on), ok(&json!([1]))),
            (ok(&on), ok(&small(1))),
            (ok(&on), ok(&small(1))),
            (ok(&on), ok(&small(1))),
            (ok(&on), failed.clone()),
            (ok(&on), ok(&json!(null))),
            (ok(&radio), failed.clone()),
            (ok(&on), ok(&small(1))),
            (ok(&on), ok(&small(2))),
        ],
        // what tells a new read is the sum of its samples: a text adds nothing to it, and `true` one
        vec![
            (ok(&on), ok(&small(1))),
            (ok(&on), ok(&small(2))),
            (ok(&on), ok(&one_more_sample(json!("7")))),
            (ok(&on), ok(&one_more_sample(json!(true)))),
        ],
    ];
    let mut cases = Vec::new();
    for script in scripts {
        // (with a status from before and with none; every step asks for it, or some do)
        for (first, every) in [(&on, 1.0), (&json!({}), 0.8), (&radio, 0.4), (&off, 1.5)] {
            let mut steps = Vec::new();
            for (n, (status, read)) in script.iter().enumerate() {
                steps.push(json!(["step", 7.0 + every * n as f64, status, read]));
                four_views(&mut steps);
            }
            cases.push(json!(["UTC", first, steps]));
        }
    }
    Live::new(cases)
});

#[test]
fn a_dialog_says_and_waits_as_pythons_after_each_step() {
    assert_eq!(DIALOGS.same(), (DIALOGS.cases.len(), 0));
    let intervals: BTreeSet<String> = (DIALOGS.after("step"))
        .map(|state| state[1][3].to_string())
        .collect();
    assert_eq!(intervals, ["0.4", "0.8"].map(str::to_owned).into());
    // (each message over the views, each error, and both at once: just after the radio goes off)
    let said = |at: usize| -> BTreeSet<&str> {
        let states = DIALOGS
            .after("step")
            .filter_map(|state| state[1][at].as_str());
        states
            .map(|text| text.split_inclusive('.').next().unwrap_or(""))
            .collect()
    };
    let unknown = "Its airView data is not what this program knows.";
    assert_eq!(
        said(1),
        ["Management radio is enabled.", "airView is disabled."].into()
    );
    assert_eq!(said(2), ["", "HTTP 500", unknown].into());
    let both = |state: &Value| state[1][1].is_string() && state[1][2].is_string();
    assert!(DIALOGS.after("step").any(both));
    // (the noise with no row says so, and with the radio on nothing: its title and its legend)
    let noises = || DIALOGS.after("draw").filter_map(|draw| draw[0].as_str());
    let noises = || noises().filter(|text| text.starts_with("Ambient Noise Level"));
    assert!(noises().any(|text| text.contains("\nGathering data...")));
    assert!(noises().any(|text| text.lines().count() == 2));
}

/// E03-REQ-24 and 25.1: random dialogs, whose steps come sooner than a second after another, at one
/// exactly, and later.
static SESSIONS: LazyLock<Live> = LazyLock::new(|| {
    let mut cases = Vec::new();
    for seed in 1..=150 {
        let mut spectrum = Spectrum::new(Rng(0xa12_7e32_0000 + seed * 7919));
        let (mut now, mut read) = (spectrum.rng.below(9000) as f64 / 8.0, spectrum.read());
        let mut steps = Vec::new();
        for _ in 0..12 {
            now += [0.4, 0.8, 0.999_999, 1.0, 1.0, 0.5, 2.25][spectrum.rng.below(7)];
            let status = match spectrum.rng.below(9) {
                0 | 1 => error("no status"),
                2 => ok(&json!({})),
                3 => ok(&status(0, PROVMODE_DISABLED)),
                4 | 5 => ok(&status(3, 1)),
                _ => ok(&running()),
            };
            let answer = match spectrum.rng.below(9) {
                0 | 1 => error("no read"),
                2 => ok(&json!({"stPowrNum": 3})),
                3 | 4 => ok(&read),
                _ => {
                    read = spectrum.read();
                    ok(&read)
                }
            };
            steps.push(json!(["step", now, status, answer]));
            for _ in 0..spectrum.rng.below(3) {
                steps.push(look(&mut spectrum.rng));
            }
        }
        // (no view alone: before the first read the waveform raises, and ends its case. They come in
        // `MODELS`, and before any read in `UNREAD`)
        steps.retain(|step| step[0] != "alone");
        let first = if seed % 2 == 0 { running() } else { json!({}) };
        cases.push(json!(["UTC", first, steps]));
    }
    Live::new(cases)
});

#[test]
fn random_dialogs_ask_for_the_status_when_pythons_do() {
    assert_eq!(SESSIONS.same(), (SESSIONS.cases.len(), 0));
    let asked = SESSIONS
        .after("step")
        .filter(|state| state[0] == true)
        .count();
    assert!((500..1500).contains(&asked), "{asked}");
}

/// Each view alone on a session that has read nothing.
static UNREAD: LazyLock<Live> = LazyLock::new(|| {
    let alone = |view| case(vec![json!(["alone", view, 40, 12, NOW])]);
    Live::new(AIRVIEW_VIEWS.map(alone).to_vec())
});

#[test]
fn a_view_with_no_read_is_pythons() {
    assert_eq!(UNREAD.same(), (3, 1));
    let answers = |i: usize| &UNREAD.answers[i][0];
    assert_eq!(answers(0)[0], "error", "the waveform");
    let rows = answers(1)[1].as_array().expect("the waterfall");
    assert!(
        rows[..12].iter().all(|row| row == "     │") && rows.len() == 13,
        "{rows:?}"
    );
    assert_eq!([answers(2), answers(3)], [&json!(["ok", null]); 2]);
    assert!(AirviewData::default().calculate().is_err());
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
        null, false, true, "", "7", " 7.5 ", "x", 0, 1, 7, -7, 2.5, 0.0, 2, [], [7], ["x"], [[7]], [{}],
        {}, {"x": 7}, {"airview": 7}, {"$num": "NaN"}, {"$num": "Infinity"}, {"$num": "-Infinity"},
        {"$num": "-0"}, {"$int": "123456789012345678901234567890"}, "nan", "inf",
    ]);
    kinds.as_array().unwrap().clone()
}

/// `value` with each of its fields, alone, of each kind and missing.
fn changed(value: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    for place in places(value) {
        for kind in kinds() {
            let mut other = value.clone();
            *other.pointer_mut(&place).unwrap() = match place.as_str() {
                // (the Python goes over as many powers as it says, and would never end)
                "/stPowrNum" if kind.get("$int").is_some() => json!(40_000),
                // (past 64 bits it is the nearest one: docs/design.md has it)
                "/provmode/timeout" if kind.get("$int").is_some() => {
                    json!(9_000_000_000_000_000_i64)
                }
                _ => kind,
            };
            out.push(other);
        }
        let (parent, key) = place.rsplit_once('/').unwrap();
        let mut other = value.clone();
        if let Some(map) = other.pointer_mut(parent).and_then(Value::as_object_mut) {
            map.shift_remove(key);
            out.push(other);
        }
    }
    out
}

/// E03-REQ-24.3: each field of a read, after one that is whole, and with the four views; and each one
/// of a status that a read fails with, that one comes with, and that the noise has no rows with.
static KINDS: LazyLock<Live> = LazyLock::new(|| {
    let mut cases = Vec::new();
    for (n, read) in changed(&small(2)).into_iter().enumerate() {
        let status = ok(&running());
        let mut steps = vec![
            json!(["step", 1.0, status, ok(&small(1))]),
            json!(["step", 2.0, status, ok(&read)]),
        ];
        // (one first, another each time: a view that raises ends its case)
        let views = (0..4).map(|k| draw(AIRVIEW_VIEWS[(n + k) % 4], 30, 12));
        steps.extend(views);
        steps.push(json!(["step", 3.0, status, ok(&small(3))]));
        steps.push(draw("waterfall", 30, 12));
        cases.push(case(steps));
    }
    let mut no_noise = small(1);
    no_noise["mediumAnze"] = json!([]);
    for status in changed(&status(2, 1)) {
        let mut steps = vec![json!(["step", 1.0, ok(&status), error("no read")])];
        steps.push(json!(["step", 2.0, ok(&status), ok(&no_noise)]));
        steps.push(draw("noise60", 80, 12));
        cases.push(json!(["UTC", {}, steps]));
    }
    Live::new(cases)
});

#[test]
fn a_field_of_another_kind_fails_where_pythons_does() {
    let (whole, failed) = KINDS.same();
    assert!(whole > 1000 && failed > 10, "{whole} read, {failed} not");
}

/// What the live cases avoid, as the Python never ends with it or answers another thing
/// (`docs/design.md`).
#[test]
fn what_the_live_cases_avoid_is_what_the_port_says() {
    let read_with = |place: &str, value: Value| {
        let mut read = small(1);
        *read.pointer_mut(place).expect(place) = value;
        answers(&case(vec![json!(["step", 1.0, ok(&running()), ok(&read)])]))
    };
    // (10^30 powers: those of the histogram, as with 40,000)
    let powers = json!({"$int": format!("1{}", "0".repeat(30))});
    let many = read_with("/stPowrNum", powers);
    assert_eq!(many, read_with("/stPowrNum", json!(40_000)));
    assert_eq!(many[0][0], "ok");
    // (an int that no float holds, in each list)
    let int = json!({"$int": format!("2{}", "0".repeat(308))});
    for place in [
        "/stFreqGridLabels/2",
        "/pwrHistogram/2/2",
        "/totalSamples/2",
        "/latestPower/2",
        "/instantPower/1/2",
        "/mediumAnze/0/2",
        "/latestAnze/0/2",
    ] {
        assert_eq!(read_with(place, int.clone())[0][0], "error", "{place}");
    }
    // (the seconds of the management radio past 64 bits: the nearest ones)
    let text = |timeout: Value| {
        let mut status = status(3, 1);
        status["provmode"]["timeout"] = timeout;
        management_radio_text(status.as_object().unwrap()).unwrap()
    };
    for (past, end) in [
        ("9223372036854775808", i64::MAX),
        ("123456789012345678901234567890", i64::MAX),
        ("-123456789012345678901234567890", i64::MIN),
    ] {
        assert_eq!(text(json!({ "$int": past })), text(json!(end)), "{past}");
    }
    assert!(text(json!(i64::MAX)).contains(&(i64::MAX / 3600).to_string()));
}

/// A kernel that grants any room (`vm.overcommit_memory` at 1) ends both programs as they fill the
/// memory: nothing is asked of them there.
fn the_kernel_refuses() {
    let how = std::fs::read_to_string("/proc/sys/vm/overcommit_memory");
    let how = how.expect("how the kernel grants its memory");
    assert_ne!(
        how.trim(),
        "1",
        "vm.overcommit_memory is 1: the kernel grants more than the memory, and this test would fill it"
    );
}

/// A case with a read that announces so many frequencies.
fn announcing(points: Value) -> Value {
    let mut read = small(1);
    read["stFreqGridNumPts"] = points;
    case(vec![json!(["step", 1.0, ok(&running()), ok(&read)])])
}

/// E03-REQ-22.2: more points than memory: in 10^13 the kernel refuses, and 10^19 is no size at all.
static HUGE: LazyLock<Live> = LazyLock::new(|| {
    the_kernel_refuses();
    let points = [
        json!(10_000_000_000_000_i64),
        json!({"$int": "10000000000000000000"}),
    ];
    Live::new(points.map(announcing).to_vec())
});

/// As many points as make a list of them a quarter of the computer's memory, with its swap.
fn a_quarter_of_the_memory() -> u64 {
    let text = std::fs::read_to_string("/proc/meminfo").expect("the computer's memory");
    let of = |name: &str| {
        let size = text.lines().find_map(|line| line.strip_prefix(name));
        let size = size.and_then(|size| size.trim().strip_suffix(" kB"));
        size.and_then(|size| size.parse::<u64>().ok()).expect(name)
    };
    (of("MemTotal:") + of("SwapTotal:")) * 1024 / 4 / 8
}

#[test]
fn more_points_than_memory_are_an_error() {
    the_kernel_refuses();
    assert_eq!(HUGE.same(), (0, 2));
    // (the kernel grants a list of a quarter, and refuses ten in one piece. For the port alone: the
    // Python asks for them one by one, and would fill the memory)
    let quarter = announcing(a_quarter_of_the_memory().into());
    for answer in [
        answers(&HUGE.cases[0]),
        HUGE.answers[0].as_array().unwrap().clone(),
        answers(&quarter),
    ] {
        assert!(
            answer[0][1].as_str().unwrap().starts_with("MemoryError"),
            "{answer:?}"
        );
    }
}

/// E03-REQ-23.4: zones of whole, half and quarter hours, with both changes of 2026 where there are
/// (Lord Howe's clock moves half an hour), and in the others the same hours.
static ZONES: LazyLock<Live> = LazyLock::new(|| {
    let zones = [
        "UTC",
        "America/Argentina/Buenos_Aires",
        "Europe/Madrid",
        "Asia/Kolkata",
        "Asia/Kathmandu",
        "Australia/Lord_Howe",
    ];
    // Madrid's, of March and October, and Lord Howe's, of April and October
    let changes = [1_774_746_000, 1_792_890_000, 1_775_314_800, 1_791_041_400];
    let after = [
        -7201.0, -1800.0, -0.25, 0.0, 59.5, 1830.0, 3600.0, 5403.0, 20_000.0, 43_210.5, 60_000.0,
    ];
    let mut cases = Vec::new();
    for zone in zones {
        for rows in [1, 5, 6, 15, 16] {
            let mut read = small(1);
            for (_, name) in NOISE_SERIES {
                read[name] = (0..rows).map(|n| json!([n % 30 + 1, 8, 20])).collect();
            }
            let mut steps = vec![json!(["feed", read])];
            for change in changes {
                for after in after {
                    let now = f64::from(change) + after;
                    steps.push(json!(["alone", "noise60", 40, 24, now]));
                    steps.push(json!(["alone", "noise3600", 40, 24, now]));
                }
            }
            cases.push(json!([zone, {}, steps]));
        }
    }
    Live::new(cases)
});

#[test]
fn the_noise_has_pythons_hours_in_every_zone() {
    assert_eq!(ZONES.same(), (ZONES.cases.len(), 0));
    // (a zone changes the text: the first noise per hour of each one, with 16 rows)
    let texts = ZONES.answers.iter().skip(4).step_by(5);
    let texts: BTreeSet<String> = texts.map(|answers| answers[2].to_string()).collect();
    assert!(texts.len() >= 4, "{texts:?}");
}

/// E03-REQ-23.1: every line of the module that the recording does not run.
#[test]
fn the_cases_run_every_line_that_gate_does_not_see() {
    let live = [&MODELS, &REAL, &DIALOGS, &SESSIONS, &KINDS, &HUGE, &ZONES];
    let live = live.map(|live| live.left.clone());
    let left = live.into_iter().reduce(|all, some| {
        let (all, some) = (all?, some?);
        Some(all.intersection(&some).cloned().collect())
    });
    // `_freq_index` with less than two labels: `labels` gives none, which `freq_axis` does not draw, or
    // two at least
    let never = ["return float(ys[0]) if ys else 0.0"].map(str::to_owned);
    match left.flatten() {
        Some(left) => assert_eq!(left, never.into(), "lines of airview.py that never ran"),
        None => left_out("the lines that the cases run, which only Python 3.12 on can count"),
    }
}

/// E03-REQ-19.3: by name and in order. A name in capitals that `__all__` gains, or loses, fails here.
#[test]
fn the_public_constants_are_pythons() {
    let script = r#"
from airos_tui.device import airview
next(lines())
say([[name, list(value.items()) if isinstance(value, dict) else value]
     for name, value in ((name, getattr(airview, name)) for name in airview.__all__)
     if name == name.upper()])
"#;
    let text = |glyphs: &[char]| glyphs.iter().collect::<String>();
    let constants = json!([
        ["AIRVIEW_IDLE", AIRVIEW_IDLE],
        ["AIRVIEW_READ", AIRVIEW_READ],
        ["AIRVIEW_RUNNING", AIRVIEW_RUNNING],
        ["AIRVIEW_STATUS_EVERY", AIRVIEW_STATUS_EVERY],
        ["AIRVIEW_VIEWS", AIRVIEW_VIEWS],
        ["CDF_FLOOR", CDF_FLOOR],
        ["CDF_LEVELS", CDF_LEVELS],
        ["INSTANT_GLYPH", INSTANT_GLYPH],
        ["NOISE_NAMES", NOISE_NAMES],
        ["NOISE_SERIES", NOISE_SERIES],
        ["POWER_GLYPHS", text(&POWER_GLYPHS)],
        ["POWER_STEPS", POWER_STEPS],
        ["PROB_GLYPHS", text(&PROB_GLYPHS)],
        ["PROB_TICKS", PROB_TICKS],
        ["WATERFALL_ROWS", WATERFALL_ROWS],
        ["WAVEFORM_BOTTOM", WAVEFORM_BOTTOM],
    ]);
    assert_eq!(python(script, &[json!(null)]), [constants]);
}

/// E03-REQ-09: `bisect_right` with its bounds, on lists out of order too, and `now // 60 * 60`.
#[test]
fn a_place_in_a_list_and_a_whole_minute_are_pythons() {
    let mut rng = Rng(0xb15e_c701);
    let mut number = || match rng.below(5) {
        0 => json!(rng.below(12) as f64 / 2.0),
        1 => json!(9_007_199_254_740_992_i64 + rng.below(4) as i64),
        2 => json!(9_007_199_254_740_992.0),
        _ => json!(rng.below(12)),
    };
    let lists: Vec<Value> = (0..3000)
        .map(|n| {
            json!([
                (0..1 + n % 9).map(|_| number()).collect::<Value>(),
                number()
            ])
        })
        .collect();
    let script = r#"
from bisect import bisect_right
for xs, x in lines():
    say([bisect_right(xs, x, lo, hi) for lo in range(len(xs) + 1) for hi in range(lo, len(xs) + 1)])
"#;
    for (list, python) in lists.iter().zip(python(script, &lists)) {
        let of = |v: &Value| Num::of(v).unwrap().unwrap();
        let xs: Vec<Num> = list[0].as_array().unwrap().iter().map(of).collect();
        let (x, ends) = (of(&list[1]), 0..=xs.len());
        let places = ends.flat_map(|lo| (lo..=xs.len()).map(move |hi| (lo, hi)));
        let places: Vec<usize> = places
            .map(|(lo, hi)| bisect_right(&xs, x, lo, hi))
            .collect();
        assert_eq!(json!(places), python, "{list}");
    }
    let mut times = vec![
        0.0,
        -0.0,
        59.999_999_999_999_99,
        60.0,
        -1e-300,
        -60.0,
        -61.5,
        NOW,
    ];
    for _ in 0..3000 {
        let minute = 60.0 * (rng.below(60_000_000) as f64 - 1e6);
        times.extend([
            minute,
            minute.next_down(),
            minute.next_up(),
            minute + rng.below(6000) as f64 / 97.0,
        ]);
    }
    let times: Vec<Value> = times.into_iter().map(Value::from).collect();
    let minutes = python("for now in lines():\n    say(int(now // 60 * 60))", &times);
    for (now, minute) in times.iter().zip(minutes) {
        assert_eq!(
            json!(whole_minute(now.as_f64().unwrap()).unwrap()),
            minute,
            "{now}"
        );
    }
}

/// The middle one of 15 times, in milliseconds.
fn median(mut turn: impl FnMut()) -> f64 {
    let mut times: Vec<f64> = (0..15)
        .map(|_| {
            let start = Instant::now();
            turn();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_unstable_by(f64::total_cmp);
    times[7]
}

/// E03-REQ-22.3: one read of the real capture and each view of it at 100 × 30, in both programs. Run
/// it by its name, with `--release --ignored --nocapture`.
#[test]
#[ignore = "it measures, and compares nothing"]
fn the_time_of_a_read_and_of_each_view() {
    let script = r#"
import statistics, time
from airos_tui.device import airview
read = next(lines())
class Device:
    def status(self):
        return {}
    def airview_data(self):
        read["totalSamples"][0] += 1
        return read
def median(turn):
    times = []
    for _ in range(15):
        start = time.perf_counter()
        turn()
        times.append((time.perf_counter() - start) * 1000)
    return statistics.median(times)
session = airview.AirviewSession(Device())
say([median(session.step)] + [median(lambda: airview.airview_text(session, view, 100, 30, time.time()))
                              for view in airview.AIRVIEW_VIEWS])
"#;
    let answer = python(script, std::slice::from_ref(&*CAPTURE)).remove(0);
    let (mut read, mut session) = (CAPTURE.clone(), AirviewSession::new(serde_json::Map::new()));
    let mut rust = vec![median(|| {
        let first = &mut read["totalSamples"][0];
        *first = (first.as_u64().unwrap() + 1).into();
        session.give_read(Ok(&read)).unwrap();
    })];
    let zone = TimeZone::system();
    let local = |second| {
        let time = zone.to_datetime(Timestamp::from_second(second).unwrap());
        Ok((time.hour().unsigned_abs(), time.minute().unsigned_abs()))
    };
    for view in AIRVIEW_VIEWS {
        rust.push(median(|| {
            airview_text(&mut session, view, 100, 30, NOW, &local).unwrap();
        }));
    }
    for (i, what) in ["one read"].iter().chain(&AIRVIEW_VIEWS).enumerate() {
        let python = answer[i].as_f64().unwrap();
        println!(
            "{what}: {python:.3} ms in Python, {:.3} ms in Rust",
            rust[i]
        );
    }
}
