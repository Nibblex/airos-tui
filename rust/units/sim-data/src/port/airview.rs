//! `airview_payload`, which the bridge keeps in Python (190 KB per case): the fingerprint test
//! and `app replay` prove it (AD-26). Its floats follow the Python's order of operations, its
//! `round()` is `round_ties_even`, its `erf` is `libm::erf`, and its draws come in the Python's
//! order: `medium`, then `hourly`, from `still`; `latestPower`, then `instantPower`, from `rng`.
//! The Python's cache of columns is left out: it only saves work, the values are the same.

use serde_json::{Value, json};

use super::pyrandom::Random;
use super::tables::{AV_FRAMES, AV_HOURS, AV_LT, AV_ST};

/// `_av_mean`: the power heard at a frequency, in its steps (v is 2v-125 dBm).
pub fn av_mean(mhz: f64, own: i64, bw: i64, busy: bool) -> f64 {
    let mut level = 9.0; // -107 dBm: the noise
    if (mhz - own as f64).abs() <= bw as f64 / 2.0 {
        level = 22.0; // -81 dBm: its own channel
    }
    if busy && (mhz - 5500.0).abs() <= 20.0 {
        level = f64::max(level, 17.0); // -91 dBm: the neighbour
    }
    level
}

/// `_av_pmf`: the share of its readings in each power step (0 to 63) around mean (sd 1.5).
pub fn av_pmf(mean: f64) -> Vec<f64> {
    let sd = 1.5;
    let edges: Vec<f64> = (0..65)
        .map(|k| 0.5 * (1.0 + libm::erf((f64::from(k) - 0.5 - mean) / (sd * 2_f64.sqrt()))))
        .collect();
    edges.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

/// `airview_payload`: its /airviewdata.cgi after frame reads: its histogram grows a little at
/// each one, its latest and instant powers change and its ambient noise (24 minutes, `AV_HOURS`
/// hours) stays as it is. Its histogram counts and their sums are computed in `i128`: from
/// |frame| near 2^61 they pass `i64`, and those are written as the bridge's `{"$int": digits}`,
/// which `py::dumps` writes as Python's unbounded ints, so every `i64` frame matches Python.
pub fn airview_payload(frame: i64, own: i64, bw: i64) -> Value {
    let (mut rng, mut still) = (Random::new(frame), Random::new(7));
    let (busy, total) = (
        frame.rem_euclid(4) < 2,
        (800 + 4 * i128::from(frame)) as f64,
    );
    let mean = |f: i64, busy: bool| av_mean(f as f64 / 1e4, own, bw, busy);
    let int =
        |n: i128| i64::try_from(n).map_or_else(|_| json!({"$int": n.to_string()}), Value::from);
    let columns: Vec<Vec<i128>> = (AV_ST.iter())
        .map(|&f| {
            let (quiet, loud) = (av_pmf(mean(f, false)), av_pmf(mean(f, true)));
            let shares = quiet.iter().zip(&loud);
            shares
                .map(|(a, b)| (total * (a + b) / 2.0).round_ties_even() as i128)
                .collect()
        })
        .collect();
    let mut heard = |f: i64| (rng.gauss(mean(f, busy), 1.5).round_ties_even() as i64).clamp(0, 63);
    let medium: Vec<Vec<i64>> = (0..24)
        .map(|row| {
            (AV_LT.iter())
                .map(|&f| {
                    ((mean(f, row % 3 == 0) + 4.0 + 3.0 * still.random()).round_ties_even() as i64)
                        .max(1)
                })
                .collect()
        })
        .collect();
    let hourly: Vec<Vec<i64>> = (0..24)
        .map(|row| {
            if row < AV_HOURS {
                (AV_LT.iter())
                    .map(|&f| {
                        ((mean(f, true) - 4.0 + still.random()).round_ties_even() as i64).max(1)
                    })
                    .collect()
            } else {
                vec![0; AV_LT.len()]
            }
        })
        .collect();
    let histogram: Vec<Vec<Value>> = (0..64)
        .map(|u| columns.iter().map(|col| int(col[u])).collect())
        .collect();
    let latest: Vec<i64> = AV_ST.iter().map(|&f| heard(f)).collect();
    let instant: Vec<Vec<i64>> = (0..AV_FRAMES)
        .map(|_| AV_ST.iter().map(|&f| heard(f)).collect())
        .collect();
    json!({"stFreqGridNumPts": AV_ST.len(), "stFreqGridLabels": *AV_ST, "stPowrMin": -125,
           "stPowrNum": 64, "stPowrDel": 2, "mtUpdateInterval": 60,
           "mtFreqGridNumPts": AV_LT.len(), "mtFreqGridLabels": *AV_LT,
           "ltUpdateInterval": 3600, "ltFreqGridNumPts": AV_LT.len(), "ltFreqGridLabels": *AV_LT,
           "pwrHistogram": histogram,
           "totalSamples": columns.iter().map(|col| int(col.iter().sum())).collect::<Vec<_>>(),
           "latestPower": latest, "instantPowerNumFrames": AV_FRAMES,
           "instantPower": instant,
           "mtTimeNum": 24, "mediumAnze": medium, "ltTimeNum": 24, "latestAnze": hourly})
}
