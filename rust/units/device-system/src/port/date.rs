//! Python's dates, as the System page needs them: `datetime.strptime` of the two formats that its
//! field takes, with the calendar that refuses a day that does not exist, and `strftime("%Y%m%d")`.
//! `tests/system.rs` compares them with CPython's.

use airos_tui_core_config::port::py::{self, Pattern};

/// `%m/%d/%Y`, as CPython's `_strptime` reads it: a month and a day with one digit or two, a day also
/// with a space before its only digit, and a year of four digits. The digits after the first may be of
/// any script.
static MONTH_DAY_YEAR: Pattern = Pattern::new(concat!(
    r"\A(?<m>1[0-2]|0[1-9]|[1-9])/",
    r"(?<d>3[0-1]|[1-2]\d|0[1-9]|[1-9]| [1-9])/(?<Y>\d\d\d\d)\z"
));
/// `%Y-%m-%d`.
static YEAR_MONTH_DAY: Pattern = Pattern::new(concat!(
    r"\A(?<Y>\d\d\d\d)-(?<m>1[0-2]|0[1-9]|[1-9])-",
    r"(?<d>3[0-1]|[1-2]\d|0[1-9]|[1-9]| [1-9])\z"
));

/// A `datetime.date`, from year 1 to 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    year: i64,
    month: i64,
    day: i64,
}

impl Date {
    /// The date, if the calendar has it.
    fn new(year: i64, month: i64, day: i64) -> Option<Self> {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        (year >= 1 && (1..=days).contains(&day)).then_some(Self { year, month, day })
    }

    /// The date that a text writes whole, in either format.
    pub fn parse(text: &str) -> Option<Self> {
        [&MONTH_DAY_YEAR, &YEAR_MONTH_DAY]
            .into_iter()
            .find_map(|format| {
                let found = format.captures(text)?;
                let number = |name: &str| py::py_int(&found[name]).ok();
                Self::new(number("Y")?, number("m")?, number("d")?)
            })
    }

    /// `str(date)`: 2024-02-29.
    pub fn iso(self) -> String {
        let Self { year, month, day } = self;
        format!("{year:04}-{month:02}-{day:02}")
    }

    /// `strftime("%Y%m%d")`, whose year has four digits always, as Python's has from 3.14 on.
    pub fn digits(self) -> String {
        let Self { year, month, day } = self;
        format!("{year:04}{month:02}{day:02}")
    }
}
