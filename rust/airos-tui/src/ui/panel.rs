//! The panel (DESIGN.md, Layout and Components; EXPERIENCE.md, Component Patterns): the sections
//! that it is given, one per row, with one empty row between two groups, and none for a section or
//! a group that is missing (E03-REQ-78.25, E03-REQ-78.26). ↑↓ moves; → and Enter go into the
//! section; Esc asks whether to disconnect, which is its caller's. Its focused section is
//! `{components.row-focused}`; with the focus in the content, the open one is
//! `{components.row-resting}` (E03-REQ-78.27).

use std::cell::Cell;

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::scroll::Window;
use super::text::{paint, put};
use super::theme::{Look, Part};
use super::widget::{Answer, Draw, ESC, Hint, enter, plain, up_down};

/// `{spacing.panel}`: its columns, before its divider.
pub const WIDTH: u16 = 18;

/// The sections, in their groups, and the one with the focus, which is open in the content.
#[derive(Clone, Debug, Default)]
pub struct Panel {
    groups: Vec<Vec<String>>,
    focus: usize,
    window: Cell<Window>,
}

impl Panel {
    /// The groups that have a section.
    pub fn new(groups: Vec<Vec<String>>) -> Self {
        let groups = groups
            .into_iter()
            .filter(|group| !group.is_empty())
            .collect();
        Self {
            groups,
            ..Self::default()
        }
    }

    /// Other groups in place of those that it had: the focus stays in its section, if that is there.
    pub fn set_groups(&mut self, groups: Vec<Vec<String>>) {
        let focused = self
            .sections()
            .get(self.focus)
            .map(|name| (*name).to_owned());
        let new = Self::new(groups);
        let is_it = |name: &&str| Some(*name) == focused.as_deref();
        self.focus = new.sections().iter().position(is_it).unwrap_or(0);
        self.groups = new.groups;
    }

    /// Its sections, in order.
    pub fn sections(&self) -> Vec<&str> {
        self.groups.iter().flatten().map(String::as_str).collect()
    }

    pub fn focus(&self) -> usize {
        self.focus
    }

    pub fn set_focus(&mut self, section: usize) {
        self.focus = section.min(self.sections().len().saturating_sub(1));
    }

    /// Its rows: a section's number, or the empty row between two groups.
    pub fn rows(&self) -> Vec<Option<usize>> {
        let mut out = Vec::new();
        let mut section = 0;
        for (i, group) in self.groups.iter().enumerate() {
            if i > 0 {
                out.push(None);
            }
            for _ in group {
                out.push(Some(section));
                section += 1;
            }
        }
        out
    }

    /// ↑↓ moves; → and Enter give the section; Esc is cancelled.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<usize> {
        let last = self.sections().len().saturating_sub(1);
        match plain(event) {
            Some(KeyCode::Up) => self.focus = self.focus.saturating_sub(1),
            Some(KeyCode::Down) => self.focus = (self.focus + 1).min(last),
            Some(KeyCode::Right | KeyCode::Enter) if !self.groups.is_empty() => {
                return Answer::Given(self.focus);
            }
            Some(KeyCode::Esc) => return Answer::Cancelled,
            _ => return Answer::Ignored,
        }
        Answer::Going
    }

    /// The keys that do something now (E03-REQ-78.22): ↑↓ with more than one section, Enter with
    /// one, and Esc.
    pub fn hints(&self) -> Vec<Hint> {
        let count = self.sections().len();
        let mut out = Vec::new();
        if count > 1 {
            out.push(Hint::new(up_down(), tr("section", &[])));
        }
        if count > 0 {
            out.push(Hint::new(&enter(), tr("open", &[])));
        }
        out.push(Hint::new(ESC, tr("disconnect", &[])));
        out
    }

    /// Draws it in `area`; `focused` when the focus is in it, else in the content.
    pub fn draw_as(
        &self,
        area: Rect,
        buf: &mut Buffer,
        look: &Look,
        focused: bool,
    ) -> Option<Position> {
        paint(buf, area, look.style(Part::Plain));
        if area.is_empty() {
            return None;
        }
        let rows = self.rows();
        let at = rows
            .iter()
            .position(|row| *row == Some(self.focus))
            .unwrap_or(0);
        let window = Window::around(
            self.window.get().offset,
            at,
            usize::from(area.height),
            rows.len(),
        );
        self.window.set(window);
        let sections = self.sections();
        let mut cursor = None;
        for (row, y) in rows
            .iter()
            .skip(window.offset)
            .take(window.shown)
            .zip(area.y..)
        {
            let Some(section) = *row else {
                continue;
            };
            let open = section == self.focus;
            let part = match (open, focused) {
                (true, true) => Part::Focused,
                (true, false) => Part::Resting,
                (false, _) => Part::Plain,
            };
            let line = Rect::new(area.x, y, area.width, 1);
            paint(buf, line, look.style(part));
            let room = area.width.saturating_sub(2);
            let name = sections.get(section).copied().unwrap_or_default();
            put(buf, (area.x + 1, y), name, room, look.style(part), look);
            if open && focused {
                cursor = Some(Position::new(area.x + 1, y));
            }
        }
        cursor
    }
}

impl Draw for Panel {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        self.draw_as(area, buf, look, true)
    }
}

/// The panel's divider (DESIGN.md's `{spacing.divider}`), down `area`'s first column.
pub fn boundary(area: Rect, buf: &mut Buffer, look: &Look) {
    for y in area.top()..area.bottom() {
        put(
            buf,
            (area.x, y),
            glyphs::VERTICAL,
            1,
            look.style(Part::Rule),
            look,
        );
    }
}
