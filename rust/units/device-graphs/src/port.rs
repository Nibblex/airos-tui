//! The Rust port of `airos_tui/device/graphs.py`.
//!
//! This file holds only the 3 recorded exports, thin over the modules below: `rust-anything refresh`
//! binds every `pub fn` here (AD-24). The charts' data and how they are drawn are in
//! `port/graphs.rs`, and Python's `sum()` in `port/sum.rs`.
//!
//! `ChartData`, `LinkGraphs` and `chart_lines`, which takes one, stay in Python behind the bindings,
//! and `tests/graphs.rs` compares them with the Python's (AD-57), and the constants.

#![forbid(unsafe_code)]

pub mod graphs;
pub mod sum;

/// Port of `fmt_chart_bps` (`airos_tui/device/graphs.py`).
pub fn fmt_chart_bps(value: f64) -> Result<String, String> {
    graphs::fmt_chart_bps(value)
}

/// Port of `sparkline` (`airos_tui/device/graphs.py`).
pub fn sparkline(values: Vec<f64>, width: i64, top: f64) -> Result<String, String> {
    graphs::sparkline(&values, width, top)
}

/// Port of `fmt_ms` (`airos_tui/device/graphs.py`).
pub fn fmt_ms(value: f64) -> Result<String, String> {
    graphs::fmt_ms(value)
}
