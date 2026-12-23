//! airView's three views in text: the waveform (how often each power is heard at each frequency, and
//! the power of the moment), the waterfall (its last 24 reads, the newest at the bottom) and the
//! ambient noise level (a row per minute, its peak, or per hour, its average; the newest at the
//! bottom).
//!
//! In text, a column is a group of its frequencies (the highest value of them) and its web's colours
//! are characters, denser the stronger: its colour scale's stops (blue, light blue, cyan, green,
//! yellow-green, yellow, orange and red) and, in its waveform, its ten bands two by two.

use airos_tui_core_config::port::js::js_str;
use airos_tui_core_config::port::py;
use serde_json::Value;

use super::data::{AirviewData, CDF_LEVELS, WATERFALL_ROWS};
use super::num::Num;

/// Its waveform's scale: from -120 dBm.
pub const WAVEFORM_BOTTOM: i64 = -120;
/// Its waveform's ten bands (the one under the median the last, its legend's 1) in five characters,
/// two bands each, with its legend's probability for them.
pub const PROB_GLYPHS: [char; 5] = ['·', '░', '▒', '▓', '█'];
pub const PROB_TICKS: [&str; 5] = ["0.5", "0.6", "0.7", "0.8", "0.9–1"];
pub const INSTANT_GLYPH: char = '•';
/// Its waterfall's and its noise's colours (a value v is 2v-125 dBm in its legend): its colour
/// scale's stops 4 (light blue), 10 (cyan), 14 (green), 18 (yellow-green), 21 (yellow) and 25
/// (orange, red from 30); under 4 (blue), blank.
pub const POWER_STEPS: [i64; 6] = [4, 10, 14, 18, 21, 25];
pub const POWER_GLYPHS: [char; 7] = [' ', '·', ':', '░', '▒', '▓', '█'];

/// The local time of a UNIX second, its hour and its minute: who draws gives it, so that nothing here
/// looks for the computer's time zone.
pub type LocalTime<'a> = &'a dyn Fn(i64) -> Result<(u8, u8), String>;

/// d3's (v3) linear ticks: about `count` round values from `lo` to `hi`, where its axes put their
/// labels (its steps here are whole: of frequencies and of dBm).
pub fn d3_ticks(lo: Num, hi: Num, count: i64) -> Result<Vec<Num>, String> {
    let (lo, hi) = if hi < lo { (hi, lo) } else { (lo, hi) };
    let (span, count) = (hi.minus(lo), Num::from(count));
    if span.partial_cmp(&Num::Int(0)) != Some(std::cmp::Ordering::Greater) || count < Num::Int(1) {
        return Ok(Vec::new());
    }
    let power = (span.over(count)?.ln() / 10f64.ln()).floor();
    let ten = 10f64.powf(py::finite(power)?);
    let mut step = if power < 0.0 {
        Num::Float(ten)
    } else {
        Num::whole(ten)?
    };
    let err = count.over(span)? * step.float();
    let times = match err {
        _ if err <= 0.15 => 10,
        _ if err <= 0.35 => 5,
        _ if err <= 0.75 => 2,
        _ => 1,
    };
    step = step.times(Num::Int(times));
    let start = Num::whole(lo.over(step)?.ceil())?.times(step);
    let last = Num::whole(hi.over(step)?.floor())?.times(step);
    let stop = last.plus(Num::Float(step.float() * 0.5));
    let ticks = (0..).map(|n| start.plus(Num::Int(n).times(step)));
    Ok(ticks.take_while(|tick| *tick < stop).collect())
}

/// The points of each column: `width` columns (fewer if there are fewer points).
fn spans(n: usize, width: usize) -> impl Iterator<Item = (usize, usize)> + Clone {
    let w = width.min(n).max(1);
    (0..w).map(move |i| (i * n / w, (i + 1) * n / w))
}

/// The highest of `values[lo:hi]` (its missing ones left out; NaN if none).
fn peak(values: &[f64], (lo, hi): (usize, usize)) -> f64 {
    let hi = hi.min(values.len());
    let values = values.get(lo..hi).unwrap_or_default();
    (values.iter()).fold(
        f64::NAN,
        |best, &v| if best.is_nan() || v > best { v } else { best },
    )
}

fn power_glyph(v: f64) -> char {
    // (none of them, for NaN)
    let passed = POWER_STEPS.iter().filter(|&&step| v >= step as f64);
    POWER_GLYPHS[passed.count()]
}

/// `bisect_right(xs, x, lo, hi)`: also Python's place in a list that is out of order, by the same
/// steps.
pub fn bisect_right(xs: &[Num], x: Num, mut lo: usize, mut hi: usize) -> usize {
    while lo < hi {
        let middle = (lo + hi) / 2;
        if x < xs[middle] {
            hi = middle;
        } else {
            lo = middle + 1;
        }
    }
    lo
}

/// Its polylinear scale: where a frequency falls between its labels, as an index.
fn freq_index(labels: &[(usize, Num)], freq: Num) -> Result<f64, String> {
    let xs: Vec<Num> = labels.iter().map(|&(_, freq)| freq).collect();
    // (its last one; `labels` gives two at least)
    let k = xs.len().saturating_sub(1).max(1);
    let j = bisect_right(&xs, freq, 1, k).min(k) - 1;
    let ((y0, x0), (y1, x1)) = (labels[j], labels[j + 1]);
    if x1 == x0 {
        return Ok(y0 as f64);
    }
    let part = freq.minus(x0).over(x1.minus(x0))?;
    Ok(y0 as f64 + part * (y1 as f64 - y0 as f64))
}

/// What a row starts with: the text of its tick, if it has one, and its axis.
fn margin(tick: Option<&str>) -> String {
    let axis = if tick.is_some() { '┤' } else { '│' };
    format!("{:>5}{axis}", tick.unwrap_or_default())
}

/// `n` rows with nothing.
fn blank(n: usize) -> impl Iterator<Item = String> {
    std::iter::repeat_n(margin(None), n)
}

/// A row of the waterfall or of the noise.
fn power_row(row: &[f64], width: usize) -> String {
    spans(row.len(), width)
        .map(|span| power_glyph(peak(row, span)))
        .collect()
}

/// Its frequency axis under a chart of `width` columns over `points` points: its line and its ticks'
/// frequencies (MHz), where its scale puts them (the first one starts at its tick, as in its web; the
/// ones that do not fit are left out).
pub fn freq_axis(model: &AirviewData, width: usize, points: usize) -> Result<Vec<String>, String> {
    let labels = model.labels();
    let mut lines = vec![format!("     └{}", "─".repeat(width))];
    let (Some(first), Some(last)) = (labels.first(), labels.last()) else {
        return Ok(lines);
    };
    if points < 2 {
        return Ok(lines);
    }
    let count = (width / 7).clamp(2, 10) as i64;
    let (mut cells, mut end) = (vec![' '; width], None);
    for (k, freq) in d3_ticks(first.1, last.1, count)?.into_iter().enumerate() {
        let col = freq_index(&labels, freq)? / (points - 1) as f64 * width as f64;
        // (`as` gives 0 for one under it)
        let col = (py::finite(col)? as usize).min(width.saturating_sub(1));
        let text: Vec<char> = js_str(&Value::from(freq.float() / 1e4)).chars().collect();
        let start = if k == 0 {
            col
        } else {
            col.saturating_sub(text.len() / 2)
        };
        let start = start.min(width.saturating_sub(text.len()));
        if end.is_some_and(|end| start <= end) {
            continue;
        }
        // (in a narrower place the text makes the row longer, as the Python's slice does)
        let to = (start + text.len()).min(cells.len());
        end = Some(start + text.len());
        cells.splice(start..to, text);
    }
    let cells: String = cells.into_iter().collect();
    lines.push(format!("      {} MHz", cells.trim_end()));
    Ok(lines)
}

/// Its Waveform View in `width` columns and `height` rows, 1 or more (and its axis): its bands, from
/// its median down (the densest) to the top one (the lightest, 93 %), and the power of the moment
/// (the next of its frames each time, as its web animates them).
pub fn waveform_lines(
    model: &mut AirviewData,
    width: usize,
    height: usize,
) -> Result<Vec<String>, String> {
    let (bottom, top) = (WAVEFORM_BOTTOM as f64, model.waveform_top());
    let step = (top as f64 - bottom) / height as f64;
    let row_of = |v: f64| ((top as f64 - v) / step) as usize; // (`v` is never over `top`)
    let row_of = |v: f64| row_of(v).min(height.saturating_sub(1));
    let frame = model.instant_frame().to_vec();
    let Some(levels) = &model.levels else {
        return Err("IndexError: airView has no levels yet".to_owned());
    };
    let spans = spans(levels.points, width);
    // (each column's levels, the lowest one first)
    let cols = spans.clone().map(|span| {
        let of: [f64; CDF_LEVELS] =
            std::array::from_fn(|c| peak(levels.level(CDF_LEVELS - 1 - c), span));
        let now = peak(&frame, span);
        (
            of,
            (bottom <= now && now <= top as f64).then(|| row_of(now)),
        )
    });
    let cols: Vec<_> = cols.collect();
    let ticks = d3_ticks(WAVEFORM_BOTTOM.into(), top.into(), 5)?;
    let mut lines = Vec::new();
    for y in 0..height {
        let p = top as f64 - (y as f64 + 0.5) * step;
        let cell = |(of, now): &([f64; CDF_LEVELS], Option<usize>)| {
            let highest = of[CDF_LEVELS - 1];
            match now {
                Some(row) if *row == y => INSTANT_GLYPH,
                _ if highest.is_nan() || p > highest => ' ',
                // the band: how many levels are under p
                _ => PROB_GLYPHS[(CDF_LEVELS - 1 - of.iter().filter(|&&v| v < p).count()) / 2],
            }
        };
        let tick = ticks.iter().find(|tick| row_of(tick.float()) == y);
        let tick = tick.map(|&tick| js_str(&tick.into()));
        let cells: String = cols.iter().map(cell).collect();
        lines.push(margin(tick.as_deref()) + &cells);
    }
    lines.extend(freq_axis(model, cols.len(), levels.points)?);
    Ok(lines)
}

/// Its Waterfall View: its rows (the newest at the bottom), blank above until it has 24, as its web
/// fills it; the ones that do not fit in `height`, 1 or more, the oldest, left out.
pub fn waterfall_lines(
    model: &AirviewData,
    width: usize,
    height: usize,
) -> Result<Vec<String>, String> {
    let rows = &model.waterfall[model.waterfall.len().saturating_sub(height)..];
    let spans = spans(rows.last().map_or(model.latest.len(), Vec::len), width);
    let mut lines: Vec<String> = blank(height.min(WATERFALL_ROWS) - rows.len()).collect();
    for row in rows {
        // (the columns of the newest one, whatever this one has)
        let cells = spans.clone().map(|span| power_glyph(peak(row, span)));
        lines.push(margin(None) + &cells.collect::<String>());
    }
    lines.extend(freq_axis(model, spans.count(), model.latest.len())?);
    Ok(lines)
}

/// The time of its time axis' tick in the minute or the hour that starts at `start`, if there is one:
/// whole minutes (or hours) multiple of `every`, by the clock.
fn noise_tick(
    start: i64,
    unit: i64,
    every: u8,
    local: LocalTime,
) -> Result<Option<String>, String> {
    let (_, minute) = local(start)?;
    let (tick, multiple) = if unit == 60 {
        (start, minute)
    } else {
        // (always inside the hour that starts there)
        let tick = start + (60 - i64::from(minute)) % 60 * 60;
        (tick, local(tick)?.0)
    };
    if multiple % every != 0 {
        return Ok(None);
    }
    let (hour, minute) = local(tick)?;
    Ok(Some(format!("{hour:02}:{minute:02}")))
}

/// The start of the minute of a UNIX time: `now // 60 * 60`, whose remainder is exact.
pub fn whole_minute(now: f64) -> Result<i64, String> {
    let past = now % 60.0;
    let before = if past < 0.0 { 60.0 } else { 0.0 };
    Ok(py::finite(now - past - before)? as i64)
}

/// Its Ambient Noise Level (its interval: Minute Peak or Hour Average): a row per minute or per hour,
/// the newest at the bottom, with its time axis (every 1, 2 or 3 of them, as its web: by how many rows
/// it has); `None` if it has no row yet. `now` is a UNIX time, and `local` gives the hours of the
/// clock.
pub fn noise_lines(
    model: &AirviewData,
    width: usize,
    height: usize,
    now: f64,
    local: LocalTime,
) -> Result<Option<Vec<String>>, String> {
    let rows = model.noise_rows();
    let Some(newest) = rows.first() else {
        return Ok(None);
    };
    let every = match rows.len() {
        16.. => 3,
        6.. => 2,
        _ => 1,
    };
    let shown = &rows[..height.min(rows.len())];
    let mut lines: Vec<String> =
        blank(height.min(WATERFALL_ROWS).saturating_sub(shown.len())).collect();
    let (end, unit) = (whole_minute(now)?, model.anze_interval);
    // (the oldest at the top)
    for (newer, row) in shown.iter().enumerate().rev() {
        let start = end - (newer as i64 + 1) * unit;
        let tick = noise_tick(start, unit, every, local)?;
        lines.push(margin(tick.as_deref()) + &power_row(row, width));
    }
    let width = spans(newest.len(), width).count();
    lines.extend(freq_axis(model, width, model.latest.len())?);
    Ok(Some(lines))
}

/// Each character with its text.
pub fn legend<T: std::fmt::Display>(
    glyphs: &[char],
    labels: impl IntoIterator<Item = T>,
) -> String {
    let each = glyphs.iter().zip(labels);
    let each: Vec<String> = each
        .map(|(glyph, label)| format!("{glyph} {label}"))
        .collect();
    each.join("  ")
}

/// Its legend of power (dBm per MHz: a value v is 2v-125), at each character's start.
pub fn power_legend() -> String {
    legend(&POWER_GLYPHS[1..], POWER_STEPS.map(|step| 2 * step - 125))
}
