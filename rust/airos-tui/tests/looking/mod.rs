//! The user of the searches of the list before connecting (E03-REQ-101 to 107.2): what they choose and
//! write in it, what they see, and the waits for what a search does. It takes `net`, `real`, `screens` and
//! `stage`.

#![allow(dead_code)] // (each test binary uses some of them)

use std::sync::Arc;

use airos_tui::ui::theme::Depth;
use airos_tui_io::settings::Colors;
use ratatui::crossterm::event::KeyCode;

use crate::net::MadeUp;
use crate::real::{Line, focused};
use crate::screens::{Case, every};
use crate::stage::{Bench, Loop, R, patiently};

pub const ANOTHER: &str = "Another address…";
pub const FIRST: &str = "Search for antennas on your network (no user or password)";
pub const AGAIN: &str = "Search again";
pub const AT: &str = "Search at an address: an IP, a range (10.3.0.0/24) or a broadcast";
pub const ACTIVELY: &str = "Active search: each address's web (even with discovery off)";
pub const FORGET: &str = "Forget these devices";
pub const PROGRAM: &str = "Program: colors and help";

/// The program on that network, its list drawn.
pub fn starts(network: &Arc<MadeUp>, line: Line) -> R<Loop> {
    let network = Arc::<MadeUp>::clone(network);
    let mut on = Line { network, ..line }.scripted("looking")?;
    on.bench.turn()?;
    Ok(on)
}

/// Runs `test` in every window and language, in both sets of colors: the ones of a terminal, and those of a text
/// console. (The other looks draw the same symbols: the widgets' tests have them all.)
pub fn each(mut test: impl FnMut(&Case)) {
    every(|case| {
        let is_console = case.look.fallback;
        let is_whole = case.look.depth == Depth::Full;
        match case.look.colors {
            Colors::Dark if is_whole => test(case),
            Colors::Light if is_console => test(case),
            _ => {}
        }
    });
}

/// A text with each run of spaces and lines as one space.
pub fn normal(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What is inside the box that is over the content: its title and its rows; none if there is no box.
fn boxed(rows: &[String]) -> Option<Vec<String>> {
    let top = rows.iter().position(|row| row.contains('┌'))?;
    let title = rows[top].split(['┌', '┐']).nth(1)?;
    let inside = rows[top + 1..]
        .iter()
        .map_while(|row| row.split('│').nth(1));
    let all = [title].into_iter().chain(inside);
    Some(all.map(str::to_owned).collect())
}

/// In English, but for what takes no text of the list.
impl Loop {
    /// The focus on the first row that has that text, from wherever it is.
    pub fn goes_to(&mut self, row: &str) -> R<()> {
        self.bench.press(KeyCode::Home)?;
        for _ in 0..40 {
            if self.focused().contains(row) {
                return Ok(());
            }
            self.bench.press(KeyCode::Down)?;
        }
        Err(format!(
            "no {row}:\n{}",
            self.bench.shown().rows().join("\n")
        ))
    }

    pub fn chooses(&mut self, row: &str) -> R<()> {
        self.goes_to(row)?;
        self.bench.press(KeyCode::Enter).map(|_| ())
    }

    /// Writes that in the field with the focus, in place of what it has, and Enter.
    pub fn writes(&mut self, text: &str) -> R<()> {
        // (a space that goes changes nothing in sight)
        let (mut before, mut same) = (Vec::new(), 0);
        while same < 3 {
            let now = self.bench.shown().rows();
            same = if now == before { same + 1 } else { 0 };
            before = now;
            self.bench.press(KeyCode::Backspace)?;
        }
        self.bench.types(text)?;
        self.bench.press(KeyCode::Enter).map(|_| ())
    }

    /// Turns until no search runs, also where a notice says something of it.
    pub fn until_over(&mut self) -> R<()> {
        self.bench
            .until("the end of the search", |bench| !is_looking(bench))
    }

    /// The same, while the clock goes on.
    pub fn passes_over(&mut self) -> R<()> {
        self.passes("the end of the search", |bench| !is_looking(bench))
    }

    /// Turns, while the clock goes on, until `done`.
    pub fn passes(&mut self, what: &str, mut done: impl FnMut(&Bench) -> bool) -> R<()> {
        let clock = Arc::clone(&self.clock);
        self.bench.until(what, |bench| {
            clock.pass(0.02);
            done(bench)
        })
    }

    /// The search that waits, once another one than those `sleeps` does, is stopped.
    pub fn stops(&mut self, sleeps: usize) -> R<()> {
        patiently("what it finds", || self.clock.sleeps() > sleeps)?;
        self.bench.press(KeyCode::Esc).map(|_| ())
    }

    /// The first search, or another one there, to its end.
    pub fn searches(&mut self) -> R<()> {
        let after = self.others().iter().any(|row| row == AGAIN);
        self.chooses(if after { AGAIN } else { FIRST })?;
        self.until_over()
    }

    /// A search at an address, to its end.
    pub fn searches_at(&mut self, place: &str) -> R<()> {
        self.chooses(AT)?;
        self.writes(place)?;
        self.until_over()
    }

    /// An active search, to its end.
    pub fn searches_actively(&mut self, place: &str, ports: &str) -> R<()> {
        self.chooses(ACTIVELY)?;
        self.writes(place)?;
        self.writes(ports)?;
        self.bench.press(KeyCode::Enter)?;
        self.until_over()
    }

    /// The row with the focus.
    pub fn focused(&self) -> String {
        focused(&self.bench.shown())
    }

    /// The rows of "Other ways" in sight.
    pub fn others(&self) -> Vec<String> {
        let rows = self.bench.shown().rows().into_iter();
        let rows = rows
            .skip_while(|row| !row.contains("─ Other ways ─"))
            .skip(1);
        let rows = rows.take_while(|row| !row.is_empty() && !row.trim_start().starts_with('─'));
        rows.map(|row| row.trim().to_owned()).collect()
    }

    /// The heading of what was found, without its line; none where there is no such group.
    pub fn heading(&self) -> Option<String> {
        let rows = self.bench.shown().rows();
        let starts = ["─ Found on ", "─ Encontradas en "];
        let row = rows
            .iter()
            .find(|row| starts.iter().any(|text| row.trim_start().starts_with(text)))?;
        Some(row.trim_matches(['─', ' ']).to_owned())
    }

    /// The value of the form's field with that label.
    pub fn field(&self, label: &str) -> String {
        let rows = self.bench.shown().rows();
        let value = |row: &String| row.trim_start().strip_prefix(label).map(str::to_owned);
        let value = rows.iter().find_map(value).unwrap_or_default();
        value.trim().to_owned()
    }

    /// The value of the box that is open: what is under the end of its text.
    pub fn in_box(&self, after: &str) -> String {
        let rows = boxed(&self.bench.shown().rows()).unwrap_or_default();
        let rows = rows.iter().map(|row| normal(row));
        let mut rows = rows.skip_while(|row| !row.contains(after)).skip(1);
        let value = rows.find(|row| !row.is_empty()).unwrap_or_default();
        // (with nothing in it, that is its buttons)
        let is_buttons = value.ends_with(" Back");
        if is_buttons { String::new() } else { value }
    }

    /// The text of the box that is over the content, or else of the content: its lines joined.
    pub fn joined(&self) -> String {
        let rows = self.bench.shown().rows();
        let rows = rows.get(1..rows.len() - 1).unwrap_or_default();
        let rows = boxed(rows).unwrap_or_else(|| rows.to_vec());
        normal(&rows.join(" ").replace(['─', '█', '░'], " "))
    }
}

/// Whether a search runs: the keys row says how to stop it, or a notice over it has the keys.
fn is_looking(bench: &Bench) -> bool {
    ["Esc stop", "Esc detener"]
        .iter()
        .any(|stop| bench.keys().contains(stop))
}
