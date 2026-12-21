//! Tabs (EXPERIENCE.md, Component Patterns; picture 12): the views of one live screen in a row, ←→
//! changing the view. When they do not fit their row they become one, `← {view} ({n} of {count}) →`
//! (E03-REQ-78.20).

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::glyphs;
use super::text::{paint, put, width};
use super::theme::{Look, Part};
use super::widget::{Answer, Draw, ESC, Hint, columns, plain};

/// Between two tabs, their spaces aside.
const GAP: u16 = 2;

/// The views, and the one in sight.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tabs {
    names: Vec<String>,
    selected: usize,
    /// Whether the focus is on them.
    pub focused: bool,
}

impl Tabs {
    pub fn new(names: Vec<String>) -> Self {
        Self {
            names,
            selected: 0,
            focused: true,
        }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    /// ←→ gives the view that it changes to; Esc goes back. ↑↓ are the view's.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<usize> {
        let last = self.names.len().saturating_sub(1);
        let to = match plain(event) {
            Some(KeyCode::Left) => self.selected.saturating_sub(1),
            Some(KeyCode::Right) => (self.selected + 1).min(last),
            Some(KeyCode::Esc) => return Answer::Cancelled,
            _ => return Answer::Ignored,
        };
        if to == self.selected {
            return Answer::Going;
        }
        self.selected = to;
        Answer::Given(to)
    }

    pub fn hints(&self) -> Vec<Hint> {
        let mut out = Vec::new();
        if self.names.len() > 1 {
            out.push(Hint::new(glyphs::LEFT_RIGHT, tr("view", &[])));
        }
        out.push(Hint::new(ESC, tr("back", &[])));
        out
    }

    /// Their columns, all in a row.
    fn width(&self) -> u16 {
        let each = self
            .names
            .iter()
            .map(|name| columns(width(name)).saturating_add(2));
        let gaps = GAP.saturating_mul(columns(self.names.len().saturating_sub(1)));
        each.fold(1, u16::saturating_add).saturating_add(gaps)
    }

    /// The one that they become when they do not fit.
    fn one(&self) -> String {
        let (n, count) = (
            (self.selected + 1).to_string(),
            self.names.len().to_string(),
        );
        let view = self.names.get(self.selected).map_or("", String::as_str);
        let values = [
            ("view", Arg::Str(view)),
            ("n", Arg::Str(&n)),
            ("count", Arg::Str(&count)),
        ];
        tr("← {view} ({n} of {count}) →", &values)
    }
}

impl Draw for Tabs {
    /// Along the first row of `area`; the cursor on the view in sight.
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let row = Rect { height: 1, ..area };
        paint(buf, row, look.style(Part::Plain));
        if area.is_empty() || self.names.is_empty() {
            return None;
        }
        let selected = look.style(if self.focused {
            Part::Focused
        } else {
            Part::Resting
        });
        if self.width() > area.width {
            let one = format!(" {} ", self.one());
            put(
                buf,
                (area.x + 1, area.y),
                &one,
                area.width.saturating_sub(1),
                selected,
                look,
            );
            return self.focused.then(|| Position::new(area.x + 2, area.y));
        }
        let mut x = area.x + 1;
        let mut cursor = None;
        for (i, name) in self.names.iter().enumerate() {
            let style = if i == self.selected {
                selected
            } else {
                look.style(Part::Plain)
            };
            let room = area.right().saturating_sub(x);
            let used = put(buf, (x, area.y), &format!(" {name} "), room, style, look);
            if i == self.selected && self.focused {
                cursor = Some(Position::new(x + 1, area.y));
            }
            x = x.saturating_add(used + GAP);
        }
        cursor
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        (room.width, 1)
    }
}
