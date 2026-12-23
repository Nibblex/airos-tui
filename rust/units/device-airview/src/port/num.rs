//! Python's ints and floats, which its airView mixes: the frequencies and the powers of a read are
//! ints, and an int that is not told from a float is another step between two of them past 2^53.

use std::cmp::Ordering;

use airos_tui_core_config::port::py::{self, Kind};
use serde_json::{Value, json};

/// A number of a read, but for a bool.
#[derive(Clone, Copy, Debug)]
pub enum Num {
    Int(i128),
    Float(f64),
}

/// The digits of an int as a float, or Python's error for one that no float holds.
pub fn int_to_float(digits: &str) -> Result<f64, String> {
    let float = digits.parse().ok().filter(|x: &f64| x.is_finite());
    float.ok_or_else(|| "OverflowError: int too large to convert to float".to_owned())
}

impl Num {
    /// The number that `v` is, if it is one: a bool is not. An int past 128 bits is its nearest
    /// float.
    pub fn of(v: &Value) -> Result<Option<Self>, String> {
        if let Some(n) = v.as_i64() {
            return Ok(Some(Self::Int(n.into())));
        }
        Ok(match py::kind(v) {
            Kind::Int(digits) => Some(match digits.parse() {
                Ok(n) => Self::Int(n),
                Err(_) => Self::Float(int_to_float(&digits)?),
            }),
            Kind::Float(x) => Some(Self::Float(x)),
            _ => None,
        })
    }

    pub fn float(self) -> f64 {
        match self {
            Self::Int(n) => n as f64,
            Self::Float(x) => x,
        }
    }

    /// An int of two ints, unless it does not fit; and else a float.
    fn with(self, other: Self, int: fn(i128, i128) -> Option<i128>, float: f64) -> Self {
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => int(a, b).map_or(Self::Float(float), Self::Int),
            _ => Self::Float(float),
        }
    }

    pub fn plus(self, other: Self) -> Self {
        self.with(other, i128::checked_add, self.float() + other.float())
    }

    pub fn minus(self, other: Self) -> Self {
        self.with(other, i128::checked_sub, self.float() - other.float())
    }

    pub fn times(self, other: Self) -> Self {
        self.with(other, i128::checked_mul, self.float() * other.float())
    }

    /// `self / other`, a float. Python's of two ints is the nearest to their quotient; this one is
    /// too while both are under 2^53.
    pub fn over(self, other: Self) -> Result<f64, String> {
        match other.float() {
            0.0 => Err("ZeroDivisionError: division by zero".to_owned()),
            by => Ok(self.float() / by),
        }
    }

    /// The int that a float without decimals is: `math.floor(x)` of its `floor()`, and `math.ceil(x)`
    /// of its `ceil()`. Python's errors for NaN and the infinities.
    pub fn whole(x: f64) -> Result<Self, String> {
        let int = py::finite(x)? as i128;
        // (`as` gives the nearest end past 128 bits)
        Ok(if int == i128::MIN || int == i128::MAX {
            Self::Float(x)
        } else {
            Self::Int(int)
        })
    }
}

impl From<f64> for Num {
    fn from(x: f64) -> Self {
        Self::Float(x)
    }
}

impl From<i64> for Num {
    fn from(n: i64) -> Self {
        Self::Int(n.into())
    }
}

/// As the bridge writes it.
impl From<Num> for Value {
    fn from(n: Num) -> Self {
        match n {
            Num::Int(n) => match i64::try_from(n) {
                Ok(n) => n.into(),
                Err(_) => json!({ "$int": n.to_string() }),
            },
            Num::Float(x) => x.into(),
        }
    }
}

/// By their values, digit by digit, as Python compares an int and a float.
impl PartialOrd for Num {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let mixed = |n: i128, x: f64| {
            let floor = x.floor();
            let whole = (!x.is_nan()).then(|| n.cmp(&(floor as i128)))?;
            Some(whole.then(if x > floor {
                Ordering::Less
            } else {
                Ordering::Equal
            }))
        };
        match (*self, *other) {
            (Self::Int(a), Self::Int(b)) => Some(a.cmp(&b)),
            (Self::Float(a), Self::Float(b)) => a.partial_cmp(&b),
            (Self::Int(a), Self::Float(b)) => mixed(a, b),
            (Self::Float(a), Self::Int(b)) => mixed(b, a).map(Ordering::reverse),
        }
    }
}

impl PartialEq for Num {
    fn eq(&self, other: &Self) -> bool {
        self.partial_cmp(other) == Some(Ordering::Equal)
    }
}
