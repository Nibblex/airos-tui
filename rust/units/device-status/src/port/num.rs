//! Python's arithmetic on the numbers that `status.py` counts with by itself, whatever kind the
//! antenna answers there: the capacities, the CPU and the memory. An int past 64 bits is the nearest
//! one of 64 (`docs/design.md`).

use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_device_wireless::port::text::quotient;
use serde_json::Value;

use super::value::{Fields, some};

/// A number; a bool is an int, 0 or 1.
#[derive(Clone, Copy, Debug)]
pub enum Num {
    Int(i64),
    Float(f64),
}

impl Num {
    pub fn of(value: &Value) -> Option<Self> {
        match py::kind(value) {
            Kind::Bool(on) => Some(Self::Int(on.into())),
            Kind::Int(digits) => Some(Self::Int(py::saturated(&digits))),
            Kind::Float(x) => Some(Self::Float(x)),
            _ => None,
        }
    }

    pub fn float(self) -> f64 {
        match self {
            Self::Int(n) => n as f64,
            Self::Float(x) => x,
        }
    }

    /// `times * self / by`, whose divisor is not 0: of ints, the float nearest to the quotient.
    pub fn times_over(self, times: i64, by: Self) -> f64 {
        let product = match self {
            Self::Int(n) => i128::from(n) * i128::from(times),
            Self::Float(x) => return times as f64 * x / by.float(),
        };
        match by {
            Self::Int(by) => over(product, by),
            Self::Float(by) => product as f64 / by,
        }
    }
}

/// `n / by` of ints, the divisor negative too, but not 0. (0 over a negative one is -0.0.)
pub fn over(n: i128, by: i64) -> f64 {
    if by < 0 {
        -quotient(n, by.saturating_neg())
    } else {
        quotient(n, by)
    }
}

/// `n // by` of ints, the divisor negative too, but not 0.
pub fn floor_over(n: i128, by: i128) -> i128 {
    let whole = n / by;
    if n % by != 0 && (n < 0) != (by < 0) {
        whole - 1
    } else {
        whole
    }
}

/// `f"{x:.{digits}f}"`.
pub fn fixed(x: f64, digits: usize) -> String {
    if x.is_nan() {
        "nan".to_owned()
    } else {
        format!("{x:.digits$}")
    }
}

pub fn unsupported(operation: char, left: &str, right: &str) -> String {
    format!("TypeError: unsupported operand type(s) for {operation}: '{left}' and '{right}'")
}

/// `f"{(fields.get(key) or 0) / 1000:.0f}"`.
pub fn thousands(fields: &Fields, key: &str) -> Result<String, String> {
    let Some(value) = some(fields, key) else {
        return Ok("0".to_owned());
    };
    let n = Num::of(value).ok_or_else(|| unsupported('/', py::py_type(value), "int"))?;
    Ok(fixed(n.times_over(1, Num::Int(1000)), 0))
}

/// `100.0 * busy / total`, with a total that is truthy.
pub fn busy_share(busy: &Value, total: &Value) -> Result<f64, String> {
    let kind = py::py_type(busy);
    let busy = Num::of(busy).ok_or_else(|| match kind {
        "str" | "list" => "TypeError: can't multiply sequence by non-int of type 'float'".into(),
        _ => unsupported('*', "float", kind),
    })?;
    let total = Num::of(total).ok_or_else(|| unsupported('/', "float", py::py_type(total)))?;
    Ok(100.0 * busy.float() / total.float())
}

/// `100 * free / total`, with a total that is truthy.
pub fn free_share(free: &Value, total: &Value) -> Result<f64, String> {
    // (100 times a text or a list is another one)
    let product = match (py::py_type(free), Num::of(free)) {
        (_, Some(Num::Int(_))) => "int",
        ("dict", _) => return Err(unsupported('*', "int", "dict")),
        (kind, _) => kind,
    };
    let numbers = Num::of(free).zip(Num::of(total));
    let (free, total) = numbers.ok_or_else(|| unsupported('/', product, py::py_type(total)))?;
    Ok(free.times_over(100, total))
}
