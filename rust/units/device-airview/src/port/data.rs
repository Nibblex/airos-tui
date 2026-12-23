//! airView's model as its web computes it (its airviewData, fed by /airviewdata.cgi): the levels of
//! the waveform, the waterfall's rows, the frames of the power of the moment, the ambient noise and
//! the labels of the frequencies. Nothing here reads the antenna: `Read` takes the answer that
//! somebody read.

use std::cmp::Ordering;

use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_core_i18n::port::catalog::n_;
use serde_json::{Map, Value};

use super::num::Num;

/// Its getWaterfallTimeBins.
pub const WATERFALL_ROWS: usize = 24;
pub const CDF_LEVELS: usize = 10;
/// Its levels start there, whatever its minimum is.
pub const CDF_FLOOR: i64 = -125;
/// The ambient noise, by its interval in seconds.
pub const NOISE_SERIES: [(i64, &str); 2] = [(60, "mediumAnze"), (3600, "latestAnze")];
pub const NOISE_NAMES: [(i64, &str); 2] = [(60, n_("Minute Peak")), (3600, n_("Hour Average"))];

/// What a read has to have: a list, an int, or a number.
const LISTS: [&str; 5] = [
    "stFreqGridLabels",
    "pwrHistogram",
    "totalSamples",
    "latestPower",
    "instantPower",
];
const INTS: [&str; 2] = ["stFreqGridNumPts", "stPowrNum"];
const NUMBERS: [&str; 2] = ["stPowrMin", "stPowrDel"];

fn is_number(v: &Value) -> bool {
    v.is_number() || matches!(py::kind(v), Kind::Int(_) | Kind::Float(_))
}

/// Whether a read has what its model computes with (its web would stop on it).
pub fn airview_usable(data: &Value) -> bool {
    let Kind::Dict(data) = py::kind(data) else {
        return false;
    };
    let has = |key: &str, is: fn(&Value) -> bool| data.get(key).is_some_and(is);
    LISTS.iter().all(|key| has(key, Value::is_array))
        && INTS
            .iter()
            .all(|key| has(key, |v| matches!(py::kind(v), Kind::Int(_))))
        && NUMBERS.iter().all(|key| has(key, is_number))
        // (its axis and its steps are worked out with them)
        && items(data, "stFreqGridLabels").iter().all(is_number)
        && has("stPowrDel", py::truthy)
}

/// The items of a list of the read; none, if it is no list.
fn items<'a>(data: &'a Map<String, Value>, key: &str) -> &'a [Value] {
    data.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// Numbers as its web reads them: what is not one is undefined (NaN in its sums).
fn numbers(values: &[Value]) -> Result<Vec<f64>, String> {
    let number = |v: &Value| match v {
        Value::Number(n) => Ok(n.as_f64().unwrap_or(f64::NAN)),
        _ => Ok(Num::of(v)?.map_or(f64::NAN, Num::float)),
    };
    values.iter().map(number).collect()
}

/// The ones of `values` that are lists, as numbers.
fn lists(values: &[Value]) -> Result<Vec<Vec<f64>>, String> {
    let lists = values.iter().filter_map(Value::as_array);
    lists.map(|list| numbers(list)).collect()
}

/// `values[i]`, as its web reads it: a missing one is undefined too.
fn at(values: &[f64], i: usize) -> f64 {
    values.get(i).copied().unwrap_or(f64::NAN)
}

/// How many times a `range()` or a `[x] * n` goes on: none under zero.
fn size(v: Num) -> usize {
    match v {
        Num::Int(n) => usize::try_from(n.max(0)).unwrap_or(usize::MAX),
        Num::Float(x) => x as usize,
    }
}

/// An answer of /airviewdata.cgi that its model computes with, without the rest of it.
#[derive(Clone, Debug)]
pub struct Read {
    /// How many frequencies it has, whatever its lists hold.
    points: usize,
    /// How many powers, and the first one and the step between them, in dBm.
    powers: usize,
    lowest: Num,
    step: Num,
    frequencies: Vec<Num>,
    /// How many times each power was heard, at each frequency; empty where it has no list.
    histogram: Vec<Vec<f64>>,
    totals: Vec<f64>,
    /// Its getTimestamp: the sum of totalSamples (it grows as the device reads).
    timestamp: f64,
    latest: Vec<f64>,
    instant: Vec<Vec<f64>>,
    /// The rows of each of `NOISE_SERIES`, the newest first, without the empty ones.
    noise: [Vec<Vec<f64>>; NOISE_SERIES.len()],
}

impl Read {
    /// What `data` says; `None` when it is not usable. An error only for an int that no float holds.
    pub fn new(data: &Value) -> Result<Option<Self>, String> {
        let map = match py::kind(data) {
            Kind::Dict(map) if airview_usable(data) => map,
            _ => return Ok(None),
        };
        // (each of them is a number: it is usable)
        let number = |key: &str| {
            let number = map.get(key).map_or(Ok(None), Num::of)?;
            Ok::<_, String>(number.unwrap_or(Num::Int(0)))
        };
        let frequencies = items(map, "stFreqGridLabels").iter().map(Num::of);
        let histogram = items(map, "pwrHistogram").iter();
        let histogram = histogram.map(|row| numbers(row.as_array().map_or(&[], Vec::as_slice)));
        let [minutes, hours] = NOISE_SERIES.map(|(_, key)| noise(items(map, key)));
        Ok(Some(Self {
            points: size(number("stFreqGridNumPts")?),
            powers: size(number("stPowrNum")?),
            lowest: number("stPowrMin")?,
            step: number("stPowrDel")?,
            frequencies: frequencies
                .filter_map(Result::transpose)
                .collect::<Result<_, _>>()?,
            histogram: histogram.collect::<Result<_, _>>()?,
            totals: numbers(items(map, "totalSamples"))?,
            timestamp: timestamp(items(map, "totalSamples"))?,
            latest: numbers(items(map, "latestPower"))?,
            instant: lists(items(map, "instantPower"))?,
            noise: [minutes?, hours?],
        }))
    }

    /// The power of a step of the histogram, or of a value of its lists, in dBm.
    fn dbm(&self, v: Num) -> f64 {
        self.lowest.plus(v.times(self.step)).float()
    }

    /// The powers of a list, in dBm.
    fn powers(&self, list: &[f64]) -> Vec<f64> {
        list.iter().map(|&v| self.dbm(v.into())).collect()
    }
}

/// The sum of the numbers of totalSamples, a bool among them.
fn timestamp(totals: &[Value]) -> Result<f64, String> {
    let mut total = 0.0;
    for v in totals {
        total += match v {
            Value::Bool(on) => f64::from(u8::from(*on)),
            _ => Num::of(v)?.map_or(0.0, Num::float),
        };
    }
    Ok(total)
}

/// Its getNoiseData: the rows of a series that are lists, without the empty ones (all of it 0: not
/// gathered yet).
fn noise(rows: &[Value]) -> Result<Vec<Vec<f64>>, String> {
    let zero = |v: &Value| match py::kind(v) {
        Kind::Bool(on) => !on,
        Kind::Int(_) | Kind::Float(_) => !py::truthy(v),
        _ => false,
    };
    let rows = rows.iter().filter_map(Value::as_array);
    let gathered = rows.filter(|row| !row.iter().all(zero));
    // (here a bool is a number: `_peak` takes it)
    let number = |v: &Value| match v {
        Value::Bool(on) => Ok(f64::from(u8::from(*on))),
        _ => Ok(Num::of(v)?.map_or(f64::NAN, Num::float)),
    };
    gathered
        .map(|row| row.iter().map(number).collect())
        .collect()
}

/// Room for `lists` lists of `points` numbers, in one piece, or an error when the kernel refuses it:
/// asked for one by one, it would give the first ones and end the process as they are written. A size
/// that it grants, between the free memory and the computer's total, may still end the process, as in
/// Python.
fn room(lists: usize, points: usize) -> Result<Vec<f64>, String> {
    let mut room = Vec::new();
    let size = lists.checked_mul(points);
    let reserved = size.is_some_and(|size| room.try_reserve_exact(size).is_ok());
    let error = || format!("MemoryError: airView announces {points} frequencies");
    reserved.then_some(room).ok_or_else(error)
}

/// Its smoothing, as it computes it: about two points to each side, but its window never lets the
/// first point go (a slip of its web: from the fourth point on, it averages the first one with one
/// point before and two after).
pub fn smooth(values: &mut [f64]) {
    let (mut total, mut count) = (0.0 + at(values, 0) + at(values, 1), 2.0);
    // (the last two that it has already written over, the older one first)
    let mut before = [0.0; 2];
    for o in 0..values.len() {
        if let Some(next) = values.get(o + 2) {
            total += next;
            count += 1.0;
        }
        if o > 2 {
            total -= before[0];
            count -= 1.0;
        }
        before = [before[1], values[o]];
        values[o] = total / count;
    }
}

/// Its CDF patches: `CDF_LEVELS` lists of a power in dBm at each frequency, the top one (93 %) first.
#[derive(Clone, Debug)]
pub struct Levels {
    /// One after another, as `room` gives them.
    cells: Vec<f64>,
    pub points: usize,
}

impl Levels {
    /// The level `k`, from the top one down.
    pub fn level(&self, k: usize) -> &[f64] {
        let start = k * self.points;
        self.cells
            .get(start..start + self.points)
            .unwrap_or_default()
    }
}

/// Its airviewData: the last read and what its views draw, as its web computes them.
#[derive(Clone, Debug)]
pub struct AirviewData {
    pub data: Option<Read>,
    /// Its l (the first read does not set it).
    last: Option<f64>,
    /// None until the first `calculate`.
    pub levels: Option<Levels>,
    /// latestPower, in dBm.
    pub latest: Vec<f64>,
    /// Its frames of instantPower, in dBm.
    pub instant: Vec<Vec<f64>>,
    /// Its rows, the oldest first (24 at most).
    pub waterfall: Vec<Vec<f64>>,
    /// Its ambient noise: 60 (Minute Peak) or 3600.
    pub anze_interval: i64,
    /// Its instant power's frame (v).
    frame: usize,
}

impl Default for AirviewData {
    fn default() -> Self {
        Self {
            data: None,
            last: None,
            levels: None,
            latest: Vec::new(),
            instant: Vec::new(),
            waterfall: Vec::new(),
            anze_interval: 60,
            frame: 0,
        }
    }
}

impl AirviewData {
    pub fn is_updated(&self, data: &Read) -> bool {
        self.last.is_none_or(|last| data.timestamp != last)
    }

    pub fn add_data(&mut self, data: Read) {
        if self.data.is_some() {
            self.last = Some(data.timestamp);
        }
        self.data = Some(data);
    }

    /// Its calculate: the powers in dBm; each frequency's ten levels (where the share of its samples
    /// above falls under 0.52, 0.47… 0.07: from about its median up), smoothed, the top one first;
    /// and a row of its waterfall. An error, with nothing changed, when the read announces so many
    /// frequencies that the kernel refuses their room; fewer than those may still be more than the free
    /// memory, and end the process (`room`).
    pub fn calculate(&mut self) -> Result<(), String> {
        let Some(d) = &self.data else {
            return Err("TypeError: airView has no read to calculate".to_owned());
        };
        let (mut cells, mut row) = (room(CDF_LEVELS, d.points)?, room(1, d.points)?);
        self.latest = d.powers(&d.latest);
        self.instant = d.instant.iter().map(|frame| d.powers(frame)).collect();

        cells.resize(CDF_LEVELS * d.points, CDF_FLOOR as f64);
        for r in 0..d.points {
            let (mut left, mut c, total) = (1.0, 0, at(&d.totals, r));
            // (past the histogram the share left is NaN, which gives no more levels)
            for (u, heard) in d.histogram.iter().enumerate().take(d.powers) {
                left -= at(heard, r) / total;
                while c < CDF_LEVELS && left < 0.52 + -0.05 * c as f64 {
                    cells[(CDF_LEVELS - 1 - c) * d.points + r] = d.dbm(Num::Int(u as i128));
                    c += 1;
                }
                if c == CDF_LEVELS || left.is_nan() {
                    break;
                }
            }
        }
        for level in cells.chunks_mut(d.points.max(1)) {
            smooth(level);
        }
        self.levels = Some(Levels {
            cells,
            points: d.points,
        });

        for s in 0..d.points {
            let v = (at(&self.latest, s) - d.lowest.float()) / d.step.float();
            row.push(if v.is_finite() {
                (v + 0.5).floor() - 1.0
            } else {
                f64::NAN
            });
        }
        if self.waterfall.len() == WATERFALL_ROWS {
            self.waterfall.remove(0);
        }
        self.waterfall.push(row);
        Ok(())
    }

    /// Its getInstantPowerFrame: each call, the next of its frames.
    pub fn instant_frame(&mut self) -> &[f64] {
        if self.instant.is_empty() {
            return &[];
        }
        let next = self.frame % self.instant.len();
        self.frame += 1;
        &self.instant[next]
    }

    /// Its getNoiseData: the rows of the ambient noise chosen (the newest first), without the empty
    /// ones.
    pub fn noise_rows(&self) -> &[Vec<f64>] {
        let chosen = |(interval, _): &(i64, &str)| *interval == self.anze_interval;
        let series = NOISE_SERIES.iter().position(chosen);
        match (&self.data, series) {
            (Some(data), Some(series)) => &data.noise[series],
            _ => &[],
        }
    }

    /// Its frequencies, none before the first read.
    fn frequencies(&self) -> &[Num] {
        self.data.as_ref().map_or(&[], |data| &data.frequencies)
    }

    /// Its getFreqDelta: the usual step between its frequencies (on a tie, the larger).
    pub fn freq_delta(&self) -> Option<Num> {
        let steps = self.frequencies().windows(2);
        let steps: Vec<Num> = steps.map(|pair| pair[1].minus(pair[0])).collect();
        let first = *steps.first()?;
        // (to Python each NaN is a step of its own, and the largest one if it comes first)
        let mut sorted = steps;
        sorted.retain(|step| !step.float().is_nan());
        sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        let mut usual = (1, first);
        for same in sorted.chunk_by(|a, b| a == b) {
            let larger = same.len() == 1 && first.float().is_nan();
            if same.len() >= usual.0 && !larger {
                usual = (same.len(), same[0]);
            }
        }
        Some(usual.1)
    }

    /// Its getLabels: (index, frequency) of the first, of each one after a jump and of the last (its
    /// frequency axis goes straight between them).
    pub fn labels(&self) -> Vec<(usize, Num)> {
        let freqs = self.frequencies();
        let (Some(&first), Some(&last)) = (freqs.first(), freqs.last()) else {
            return Vec::new();
        };
        let step = self.freq_delta();
        let mut out = vec![(0, first)];
        for (i, pair) in freqs.windows(2).enumerate() {
            if Some(pair[1].minus(pair[0])) != step {
                out.push((i + 1, pair[1]));
            }
        }
        out.push((freqs.len() - 1, last));
        out
    }

    /// Its waveform's scale goes from -120 dBm up to 20 dB over the first of -120, -80, -40 and 0
    /// that the bottoms of its bands (its y0) do not pass (else, 0).
    pub fn waveform_top(&self) -> i64 {
        let below = |levels: &Levels| {
            // (the bottom of the last band is -130)
            let last = (levels.points > 0).then_some(-130.0);
            let bottoms = levels.cells.iter().skip(levels.points).copied();
            bottoms
                .chain(last)
                .fold(-200.0, |high, y0| if y0 > high { y0 } else { high })
        };
        let high = self.levels.as_ref().map_or(-200.0, below);
        let tops = [-120, -80, -40, 0];
        let top = tops.into_iter().find(|&r| high <= r as f64);
        top.unwrap_or(0) + 20
    }
}
