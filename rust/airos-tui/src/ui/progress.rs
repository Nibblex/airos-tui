//! A progress (EXPERIENCE.md, Component Patterns): in a box, what it does now, how much is done if
//! known, as a meter, and the seconds. Esc stops it when it can be stopped; finishing is its
//! caller's.

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::boxes;
use super::meter::Meter;
use super::text::{put, width, wrap};
use super::theme::{Kind, Look, Part};
use super::widget::{Answer, Draw, ESC, Hint, columns, plain};

/// The most columns inside its box.
const INSIDE: u16 = 50;

/// What is under way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// What it does now.
    pub doing: String,
    /// How much is done, of how much, if known.
    pub done: Option<(u64, u64)>,
    /// The seconds since it started.
    pub seconds: u64,
    /// Whether Esc stops it.
    pub stoppable: bool,
}

impl Progress {
    pub fn new(doing: impl Into<String>) -> Self {
        Self {
            doing: doing.into(),
            ..Self::default()
        }
    }

    /// That of a command that was stopped, until it ends: no key stops it (E03-REQ-88.5).
    pub fn stopping() -> Self {
        Self::new(tr("Stopping…", &[]))
    }

    /// Esc, when it can be stopped: stopped.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<()> {
        match plain(event) {
            Some(KeyCode::Esc) if self.stoppable => Answer::Cancelled,
            _ => Answer::Ignored,
        }
    }

    pub fn hints(&self) -> Vec<Hint> {
        if self.stoppable {
            vec![Hint::new(ESC, tr("stop", &[]))]
        } else {
            Vec::new()
        }
    }

    /// Its seconds, as they are shown.
    fn seconds_text(&self) -> String {
        let seconds = self.seconds.to_string();
        tr("{seconds} s", &[("seconds", Arg::Str(&seconds))])
    }

    /// Its lines in `inside` columns: what it does, the meter's row if it has one, the seconds.
    fn rows(&self, inside: u16) -> u16 {
        let doing = wrap(&self.doing, usize::from(inside)).len();
        columns(doing + usize::from(self.done.is_some()) + 1)
    }
}

impl Draw for Progress {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let inside = boxes::draw(area, buf, "", Kind::Plain, look);
        if inside.is_empty() {
            return None;
        }
        let style = look.style(Part::Plain);
        let mut y = inside.y;
        let lines = wrap(&self.doing, usize::from(inside.width));
        let room = usize::from(inside.height)
            .saturating_sub(1)
            .saturating_sub(usize::from(self.done.is_some()));
        for line in lines.iter().take(room.max(1)) {
            put(buf, (inside.x, y), line, inside.width, style, look);
            y += 1;
        }
        if let Some((done, of)) = self.done
            && y < inside.bottom()
        {
            Meter::new(done, of).draw(Rect::new(inside.x, y, inside.width, 1), buf, look);
            y += 1;
        }
        if y < inside.bottom() {
            put(
                buf,
                (inside.x, y),
                &self.seconds_text(),
                inside.width,
                look.style(Part::Muted),
                look,
            );
        }
        None
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        let meter = if self.done.is_some() { INSIDE } else { 0 };
        let wanted = columns(width(&self.doing))
            .max(columns(width(&self.seconds_text())))
            .max(meter)
            .min(INSIDE);
        let across = wanted.min(room.width.saturating_sub(2 * boxes::EDGE));
        let rows = self
            .rows(across)
            .min(room.height.saturating_sub(2 * boxes::EDGE));
        boxes::outer((across, rows))
    }
}
