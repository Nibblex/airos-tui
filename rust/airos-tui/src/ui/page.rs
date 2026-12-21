//! A page of data (EXPERIENCE.md, Texts that do not fit; E03-REQ-78.12, E03-REQ-78.13): its heading
//! and its text, wrapped. Taller than its place, it shows its first lines, its scroll mark and how
//! many are left, and Enter goes into it, to scroll with ↑↓; Esc and ← go back. The help of a screen
//! is a page that fills the window (the frame's `?`).

use std::cell::Cell;

use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::heading::Heading;
use super::scroll::{self, Window};
use super::text::{paint, put, wrap};
use super::theme::{Look, Part};
use super::widget::{Answer, Draw, ESC, Hint, columns, enter, plain, up_down};

/// A page, and how far it is scrolled.
#[derive(Clone, Debug, Default)]
pub struct Page {
    title: String,
    text: String,
    offset: usize,
    /// Whether it has the focus, to scroll.
    scrolling: bool,
    /// Whether it was made with the focus, which it then keeps.
    entered: bool,
    window: Cell<Window>,
}

impl Page {
    pub fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            ..Self::default()
        }
    }

    /// With the focus already, as the help.
    #[must_use]
    pub fn entered(self) -> Self {
        Self {
            scrolling: true,
            entered: true,
            ..self
        }
    }

    pub fn scrolling(&self) -> bool {
        self.scrolling
    }

    /// The first line in sight.
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// Enter goes into it when it scrolls, and ↑↓, PgUp, PgDn, Home and End scroll it; Esc and ←
    /// go back, out of it if Enter went into it.
    pub fn key(&mut self, event: &KeyEvent) -> Answer<()> {
        let window = self.window.get();
        let code = plain(event);
        if matches!(code, Some(KeyCode::Esc | KeyCode::Left)) {
            self.scrolling &= self.entered;
            return Answer::Cancelled;
        }
        if !self.scrolling {
            if code == Some(KeyCode::Enter) && window.scrolls() {
                self.scrolling = true;
                return Answer::Going;
            }
            return Answer::Ignored;
        }
        let last = window.total.saturating_sub(window.shown);
        let page = window.shown.max(1);
        // (from what was in sight: an offset of a narrower window can be past it)
        let offset = self.offset.min(last);
        self.offset = match code {
            Some(KeyCode::Up) => offset.saturating_sub(1),
            Some(KeyCode::Down) => (offset + 1).min(last),
            Some(KeyCode::PageUp) => offset.saturating_sub(page),
            Some(KeyCode::PageDown) => (offset + page).min(last),
            Some(KeyCode::Home) => 0,
            Some(KeyCode::End) => last,
            _ => return Answer::Ignored,
        };
        Answer::Going
    }

    pub fn hints(&self) -> Vec<Hint> {
        let scrolls = self.window.get().scrolls();
        let mut out = Vec::new();
        if scrolls && self.scrolling {
            out.push(Hint::new(up_down(), tr("scroll", &[])));
        } else if scrolls {
            out.push(Hint::new(&enter(), tr("scroll", &[])));
        }
        out.push(Hint::new(ESC, tr("back", &[])));
        out
    }

    /// Its lines in a page `width` columns wide, and whether they scroll in `rows`.
    fn lines(&self, width: u16, rows: usize) -> (Vec<String>, bool) {
        let lines = wrap(&self.text, usize::from(width.saturating_sub(2)));
        if lines.len() <= rows {
            return (lines, false);
        }
        (wrap(&self.text, usize::from(width.saturating_sub(4))), true)
    }
}

impl Draw for Page {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        paint(buf, area, look.style(Part::Plain));
        let heading = u16::from(!self.title.is_empty());
        if area.height <= heading || area.width < 3 {
            return None;
        }
        if heading == 1 {
            Heading::new(self.title.clone()).draw(area, buf, look);
        }
        let rows = usize::from(area.height - heading);
        let (lines, scrolls) = self.lines(area.width, rows);
        let shown = rows - usize::from(scrolls);
        let window = Window::around(self.offset, self.offset, shown, lines.len());
        self.window.set(window);
        let text = area.width.saturating_sub(if scrolls { 4 } else { 2 });
        let style = look.style(Part::Plain);
        let top = area.y + heading;
        for (line, y) in lines
            .iter()
            .skip(window.offset)
            .take(window.shown)
            .zip(top..)
        {
            put(buf, (area.x + 1, y), line, text, style, look);
        }
        if scrolls {
            let left = Rect::new(area.x + 1, area.bottom() - 1, text, 1);
            scroll::left(left, buf, window, look);
            scroll::mark(
                Rect::new(area.right() - 1, top, 1, columns(rows)),
                buf,
                window,
                look,
            );
        }
        self.scrolling.then(|| Position::new(area.x + 1, top))
    }
}
