//! The graphs of the airOS 8 web's main page: capacity, throughput and latency over the last 120
//! points, of this device and of the other end, kept as its chart data is kept (its data model and
//! how its chart controller feeds it from each status.cgi) and drawn with text. Nothing here reads
//! the antenna: `feed` takes the status that somebody read.

use airos_tui_core_config::port::config::{dict, int};
use airos_tui_core_config::port::js::{js_round, js_to_fixed};
use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_core_i18n::port::catalog::{n_, tr};
use serde_json::{Map, Value};

use super::sum::{Num, float, mean};

/// Its graphsTickCount.
pub const GRAPH_POINTS: usize = 120;
/// The series of a chart. The ones of a pair are together, RX first: `CAPACITY + TX` is
/// `capacity_tx`.
pub const SERIES: [&str; 7] = [
    "rx",
    "tx",
    "capacity_rx",
    "capacity_tx",
    "average_capacity_rx",
    "average_capacity_tx",
    "latency",
];
const RX: usize = 0;
const TX: usize = 1;
const CAPACITY: usize = 2;
const AVERAGE: usize = 4;
const LATENCY: usize = 6;

const BLOCKS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// What a status that lacks a field gives of it.
static NOTHING: Value = Value::Null;

/// Its handle_overwrap: what a byte counter went up, also when it wrapped around (not below 0: a
/// 64-bit counter that starts again, a station that came back, is not a wrap).
fn overwrap(now: f64, last: f64) -> f64 {
    if now < last {
        if last > 2147483647.0 {
            let up = 4294967295.0 - last + now;
            return if up > 0.0 { up } else { 0.0 };
        }
        return if now + last < 2415919103.0 {
            now
        } else {
            2147483647.0 - last + now
        };
    }
    now - last
}

/// To a tenth, as JavaScript rounds.
fn tenth(value: f64) -> Result<f64, String> {
    Ok(py::finite((10.0 * value + 0.5).floor())? / 10.0)
}

/// `float(value or 0)`.
fn float_or_zero(value: &Value) -> Result<f64, String> {
    if py::truthy(value) {
        float(value)
    } else {
        Ok(0.0)
    }
}

/// `value or 0`, a number.
fn number_or_zero(value: &Value) -> Result<Num, String> {
    if py::truthy(value) {
        Num::of(value)
    } else {
        Ok(Num::Int(0))
    }
}

/// One of its charts' data: the samples of each status read (rates from the byte counters, in
/// bits/s; capacity, in bits/s; latency, in ms) are averaged into a point every interval, from the
/// third one on; the last `GRAPH_POINTS` points, zeros at first.
#[derive(Clone, Debug)]
pub struct ChartData {
    /// The points of each of `SERIES`, the newest last.
    pub points: [Vec<f64>; SERIES.len()],
    samples: [Vec<Num>; SERIES.len()],
    /// The last value of each byte counter.
    last: [Option<f64>; 2],
    ticks: u64,
}

impl Default for ChartData {
    fn default() -> Self {
        Self {
            points: std::array::from_fn(|_| vec![0.0; GRAPH_POINTS]),
            samples: Default::default(),
            last: [None; 2],
            ticks: 0,
        }
    }
}

impl ChartData {
    /// Its addValues: the counters and the milliseconds since the last read.
    pub fn add_bytes(&mut self, rx: &Value, tx: &Value, ms: f64) -> Result<(), String> {
        if ms <= 0.0 {
            return Ok(());
        }
        for (side, value) in [(RX, rx), (TX, tx)] {
            let mut rate = 0.0;
            if py::truthy(value) {
                let now = float(value)?;
                // (its first one: NaN, so 0)
                rate = self.last[side]
                    .map_or(f64::NAN, |last| 1000.0 * overwrap(now, last) / ms * 8.0);
                self.last[side] = Some(now);
            }
            self.samples[side].push(Num::Float(rate));
        }
        Ok(())
    }

    pub fn add_capacity(&mut self, rx_kbps: &Value, tx_kbps: &Value) -> Result<(), String> {
        for (side, value) in [(RX, rx_kbps), (TX, tx_kbps)] {
            let capacity = number_or_zero(value)?.thousand();
            self.samples[CAPACITY + side].push(capacity);
            self.samples[AVERAGE + side].push(capacity);
        }
        Ok(())
    }

    pub fn add_latency(&mut self, ms: &Value) -> Result<(), String> {
        self.samples[LATENCY].push(Num::Float(float_or_zero(ms)?));
        Ok(())
    }

    /// Its updateAvgValues: a new point of each series.
    pub fn tick(&mut self) -> Result<(), String> {
        self.ticks += 1;
        let mut avg = [0.0; SERIES.len()];
        for (avg, samples) in avg.iter_mut().zip(&mut self.samples) {
            *avg = mean(samples);
            samples.clear();
        }
        for side in [RX, TX] {
            // (the capacity, never under the throughput)
            if avg[CAPACITY + side] < avg[side] {
                avg[CAPACITY + side] = avg[side];
            }
        }
        avg[LATENCY] = if avg[LATENCY].is_nan() {
            self.points[LATENCY].last().copied().unwrap_or_default()
        } else {
            tenth(avg[LATENCY])?
        };
        if self.ticks <= 2 {
            return Ok(());
        }
        for (points, value) in self.points.iter_mut().zip(avg) {
            points.rotate_left(1);
            if let Some(newest) = points.last_mut() {
                *newest = if value.is_nan() { 0.0 } else { value };
            }
        }
        Ok(())
    }
}

/// A `dict` inside the status, `… or {}`: none when it is missing or empty.
#[derive(Clone, Copy)]
struct Part<'a>(Option<&'a Map<String, Value>>);

impl<'a> Part<'a> {
    fn get(self, key: &str) -> &'a Value {
        self.0.and_then(|map| map.get(key)).unwrap_or(&NOTHING)
    }

    fn part(self, key: &str) -> Result<Self, String> {
        let value = self.get(key);
        Ok(Self(if py::truthy(value) {
            Some(dict(value)?)
        } else {
            None
        }))
    }

    /// `_int(….get(key)) or 0`.
    fn int(self, key: &str) -> Result<i128, String> {
        Ok(int(self.get(key))?.unwrap_or(0).into())
    }

    /// Whether a text of it starts with one of `starts` (`str()` of no other value does).
    fn starts_with(self, key: &str, starts: &[&str]) -> bool {
        let text = self.get(key).as_str().unwrap_or_default();
        starts.iter().any(|start| text.starts_with(start))
    }
}

/// What a `for` that wants dicts goes over in `value or []`. The Python raises with a number, and a
/// text and a dict give it texts.
fn items(value: &Value) -> Result<&[Value], String> {
    match py::kind(value) {
        _ if !py::truthy(value) => Ok(&[]),
        Kind::List(items) => Ok(items),
        _ => {
            let kind = py::py_type(value);
            Err(format!("TypeError: a list was expected, not '{kind}'"))
        }
    }
}

/// The status of the first wireless interface.
fn wireless_interface(st: Part<'_>) -> Result<Part<'_>, String> {
    for interface in items(st.get("interfaces"))? {
        let interface = Part(Some(dict(interface)?));
        if interface.starts_with("ifname", &["ath", "wlan"]) {
            return interface.part("status");
        }
    }
    Ok(Part(None))
}

/// The stations of the status: its dicts with a MAC. No item of a text or of a dict is one.
fn stations(w: Part<'_>) -> Result<Vec<Part<'_>>, String> {
    let sta = w.get("sta");
    if matches!(py::kind(sta), Kind::Str(_) | Kind::Dict(_)) {
        return Ok(Vec::new());
    }
    let dicts = items(sta)?.iter().filter_map(|s| dict(s).ok());
    let stations = dicts.map(|s| Part(Some(s)));
    Ok(stations.filter(|s| py::truthy(s.get("mac"))).collect())
}

/// Whether two MACs are one key of a Python's dict: 1, 1.0 and `True` are, two NaN too (its `json`
/// gives one object for all of them), and 1 and `"1"` are not.
fn same_key(a: &Value, b: &Value) -> bool {
    let number = |v: &Value| match py::kind(v) {
        Kind::Bool(b) => Some(u8::from(b).to_string()),
        Kind::Int(digits) => Some(digits),
        Kind::Float(x) if x.fract() == 0.0 => Some(py::whole_str(x)),
        Kind::Float(x) => Some(py::float_repr(x)),
        _ => None,
    };
    match (a.as_str(), b.as_str()) {
        (Some(a), Some(b)) => a == b,
        (None, None) => number(a).is_some_and(|a| Some(a) == number(b)),
        _ => false,
    }
}

/// The two charts of its main page, fed as its chart controller feeds them: this device (its
/// wireless interface, its isolated capacity and the mean latency of its stations) and each station
/// (what the station sends and receives, its capacity and latency).
#[derive(Clone, Debug, Default)]
pub struct LinkGraphs {
    pub local: ChartData,
    /// Each station's MAC, as the status wrote it first, and its chart, in the order in which they
    /// came. One that goes keeps its chart.
    pub stations: Vec<(Value, ChartData)>,
    /// The uptime and the timestamp of the last status.
    last: Option<(i128, i128)>,
}

impl LinkGraphs {
    /// The chart of the station with that MAC.
    pub fn station(&self, mac: &Value) -> Option<&ChartData> {
        let found = self.stations.iter().find(|(key, _)| same_key(key, mac));
        found.map(|(_, chart)| chart)
    }

    /// The chart of the station with that MAC, a new one if it had none.
    fn chart(&mut self, mac: &Value) -> Result<&mut ChartData, String> {
        if matches!(py::kind(mac), Kind::List(_) | Kind::Dict(_)) {
            let kind = py::py_type(mac);
            return Err(format!("TypeError: a station's MAC is a '{kind}'"));
        }
        let at = self.stations.iter().position(|(key, _)| same_key(key, mac));
        let at = at.unwrap_or_else(|| {
            self.stations.push((mac.clone(), ChartData::default()));
            self.stations.len() - 1
        });
        Ok(&mut self.stations[at].1)
    }

    /// One status.cgi (airOS 8), and a point of each chart. A field of another kind is an error
    /// wherever the Python raises, in the port's own words (`docs/design.md`).
    pub fn feed(&mut self, st: &Map<String, Value>) -> Result<(), String> {
        let st = Part(Some(st));
        let (host, w) = (st.part("host")?, st.part("wireless")?);
        let (uptime, stamp) = (host.int("uptime")?, host.int("timestamp")?);
        let ms = self.last.map_or(0, |(last_uptime, last)| {
            let up = 1000 * (uptime - last_uptime);
            let ms = if stamp < last {
                4294967295 - last + 1 + stamp
            } else {
                stamp - last
            };
            if ms > up + 1000 { up } else { ms }
        });
        let (ms, ap) = (ms as f64, w.starts_with("mode", &["ap"]));
        // (what the access point receives is its uplink, and what a station receives the downlink)
        let sides = |rx, tx| if ap { (rx, tx) } else { (tx, rx) };
        let (wlan, poll, stations) = (wireless_interface(st)?, w.part("polling")?, stations(w)?);

        let latencies = stations.iter().map(|s| number_or_zero(s.get("tx_latency")));
        let latencies: Vec<Num> = latencies.collect::<Result<_, String>>()?;
        let latency = if stations.is_empty() {
            0.0
        } else {
            tenth(mean(&latencies))?
        };
        let (rx, tx) = sides(poll.get("ul_capacity"), poll.get("dl_capacity"));
        (self.local).add_bytes(wlan.get("rx_bytes"), wlan.get("tx_bytes"), ms)?;
        self.local.add_capacity(rx, tx)?;
        self.local.add_latency(&Value::from(latency))?;
        for s in stations {
            let (stats, airmax) = (s.part("stats")?, s.part("airmax")?);
            let (rx, tx) = sides(airmax.get("dl_capacity"), airmax.get("ul_capacity"));
            let chart = self.chart(s.get("mac"))?;
            chart.add_bytes(stats.get("tx_bytes"), stats.get("rx_bytes"), ms)?;
            chart.add_capacity(rx, tx)?;
            chart.add_latency(s.get("tx_latency"))?;
        }
        self.last = Some((uptime, stamp));
        self.local.tick()?;
        for (_, chart) in &mut self.stations {
            chart.tick()?;
        }
        Ok(())
    }
}

/// Its formatBPS as its graphs show it: bps, kbps or Mbps, with its normalize_float (the stations
/// table writes them with fixed decimals).
pub fn fmt_chart_bps(value: f64) -> Result<String, String> {
    let (value, unit) = if js_round(value)? < 1000 {
        (value, "bps")
    } else if js_round(value / 1000.0)? < 1000 {
        (value / 1000.0, "kbps")
    } else {
        (value / 1e6, "Mbps")
    };
    let digits = match value {
        _ if value > 100.0 => 0,
        _ if value > 10.0 => 1,
        _ => 2,
    };
    let text = if value == 0.0 {
        "0".to_owned()
    } else {
        js_to_fixed(value, digits)?
    };
    Ok(format!("{text} {unit}"))
}

/// `max()` of floats: the first of the highest.
fn highest(values: impl IntoIterator<Item = f64>) -> f64 {
    let highest = values.into_iter().reduce(|a, b| if b > a { b } else { a });
    highest.unwrap_or(f64::NAN)
}

/// The points in `width` columns (the highest of each group), from ▁ to █ up to `top`.
pub fn sparkline(values: &[f64], width: i64, top: f64) -> Result<String, String> {
    if width == 0 {
        return Err("ZeroDivisionError: division by zero".to_owned());
    }
    let group = (values.len() as f64 / width as f64).ceil().max(1.0) as usize;
    let cols: Vec<f64> = (values.chunks(group))
        .map(|group| highest(group.iter().copied()))
        .collect();
    // (`cols[-width:]`, whose negative width leaves out the first ones)
    let size = usize::try_from(width.unsigned_abs()).unwrap_or(usize::MAX);
    let first = if width > 0 {
        cols.len().saturating_sub(size)
    } else {
        size.min(cols.len())
    };
    let block = |&v: &f64| match v {
        _ if top <= 0.0 || v <= 0.0 => Ok(' '),
        _ => {
            let level = py::finite(v / top * 8.0)?.min(7.0);
            Ok(BLOCKS[level as usize])
        }
    };
    cols[first..].iter().map(block).collect()
}

pub fn fmt_ms(value: f64) -> Result<String, String> {
    let text = js_to_fixed(value, 1)?;
    let text = text.trim_end_matches('0').trim_end_matches('.');
    Ok(format!("{text} ms"))
}

/// A line of a block: its label, its series (an index of `SERIES`) and how the value is written.
pub type ChartRow = (&'static str, usize, fn(f64) -> Result<String, String>);

/// What each block shows.
pub const CHART_ROWS: [ChartRow; 5] = [
    (n_("Capacity RX"), CAPACITY + RX, fmt_chart_bps),
    (n_("Capacity TX"), CAPACITY + TX, fmt_chart_bps),
    (n_("Throughput RX"), RX, fmt_chart_bps),
    (n_("Throughput TX"), TX, fmt_chart_bps),
    (n_("Latency"), LATENCY, fmt_ms),
];

/// A block of the screen: a line per series (capacity and throughput share the scale of their
/// direction, as its chart's axis); `average`: the capacity as its "average" chart (an access point
/// in PtMP), which is not raised to the throughput.
pub fn chart_lines(chart: &ChartData, width: u16, average: bool) -> Result<Vec<String>, String> {
    let line = |&(label, series, fmt): &ChartRow| {
        let capacity = (CAPACITY..AVERAGE).contains(&series);
        let points = if average && capacity {
            &chart.points[series - CAPACITY + AVERAGE]
        } else {
            &chart.points[series]
        };
        let top = if series == LATENCY {
            highest(points.iter().copied())
        } else {
            let side = series % 2;
            let both = [&chart.points[CAPACITY + side], &chart.points[side]];
            highest(both.into_iter().flatten().copied())
        };
        let (label, newest) = (tr(label, &[]), points.last().copied().unwrap_or_default());
        let (drawn, columns) = (sparkline(points, width.into(), top)?, usize::from(width));
        Ok(format!("{label:<15}{drawn:<columns$}  {}", fmt(newest)?))
    };
    CHART_ROWS.iter().map(line).collect()
}
