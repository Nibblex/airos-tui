//! The bar (DESIGN.md, Layout and Components; EXPERIENCE.md, Component Patterns): the first row, in
//! `{components.bar}`, with the device, its model, its firmware and its address at the left, and the
//! signal at the right while something reads it (E03-REQ-78.23). Where it does not fit, the model
//! goes, then the firmware, then the signal (E03-REQ-78.24). The state of the changes comes with E04.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::text::{paint, put, width};
use super::theme::{Look, Part};
use super::widget::{Draw, columns};

/// What the bar says: the last that the session gave (C19's `Connected` and `Reading`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bar {
    pub device: String,
    pub model: String,
    pub firmware: String,
    pub address: String,
    /// The signal, as its section writes it, while it reads the status.
    pub signal: Option<String>,
}

impl Bar {
    /// Its left part, with the model and the firmware or without: `{device}  {model} · {firmware} ·
    /// {address}`, `{device} · {firmware} · {address}`, `{device} · {address}`.
    pub fn left(&self, model: bool, firmware: bool) -> String {
        let mut rest: Vec<&str> = Vec::new();
        if model {
            rest.push(&self.model);
        }
        if firmware {
            rest.push(&self.firmware);
        }
        rest.push(&self.address);
        rest.retain(|part| !part.is_empty());
        let rest = rest.join(&format!(" {} ", glyphs::DOT));
        let after = if model && !self.model.is_empty() {
            "  ".to_owned()
        } else {
            format!(" {} ", glyphs::DOT)
        };
        match (self.device.is_empty(), rest.is_empty()) {
            (_, true) => self.device.clone(),
            (true, false) => rest,
            (false, false) => format!("{}{after}{rest}", self.device),
        }
    }

    /// What it shows in `across` columns: its left part, and the signal if it is there.
    pub fn parts(&self, across: u16) -> (String, Option<&str>) {
        let signal = self.signal.as_deref().filter(|signal| !signal.is_empty());
        let ways = [(true, true), (false, true), (false, false)];
        for (model, firmware) in ways {
            let left = self.left(model, firmware);
            let right = signal.map_or(0, |right| width(right) + 2);
            if width(&left) + right + 2 <= usize::from(across) {
                return (left, signal);
            }
        }
        (self.left(false, false), None)
    }
}

impl Draw for Bar {
    /// Along the first row of `area`, with a column at each end.
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let row = Rect { height: 1, ..area };
        let style = look.style(Part::Bar);
        paint(buf, row, style);
        if area.width < 3 {
            return None;
        }
        let (left, right) = self.parts(area.width);
        let room = area.width - 2;
        put(buf, (area.x + 1, area.y), &left, room, style, look);
        if let Some(right) = right {
            let at = area.right() - 1 - columns(width(right));
            put(buf, (at, area.y), right, columns(width(right)), style, look);
        }
        None
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        (room.width, 1)
    }
}
