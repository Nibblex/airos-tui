//! The window's frame (DESIGN.md, Layout & Spacing; EXPERIENCE.md, Interaction Primitives and
//! Responsive & Platform): it places the bar, the panel, the content and the keys row, and a box over
//! the content; it takes Tab, `?` and `c`, and says where every other key goes. Its owner, the event
//! loop of story 10, decides when to draw.
//!
//! From 80×22 the panel stands beside the content (E03-REQ-78.28); below that and from 60×18, the
//! content or the panel alone, as the focus is (E03-REQ-78.29); below 60×18, one sentence asks for a
//! bigger window (E03-REQ-78.33). What it holds does not change with the window's size, so it draws
//! the same when the window grows back (E03-REQ-78.34).

use std::cell::Cell;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_io::data::DataDir;
use airos_tui_io::settings::{Colors, remember_colors};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use super::bar::Bar;
use super::boxes;
use super::keys;
use super::page::Page;
use super::panel::{self, Panel};
use super::text::{paint, put, wrap};
use super::theme::{Look, Part};
use super::widget::{Answer, Draw, Hint, TAB, plain, written};

/// The smallest window that it draws, and the smallest with the panel beside the content.
pub const SMALLEST: (u16, u16) = (60, 18);
pub const BESIDE: (u16, u16) = (80, 22);

/// Where the focus is: the panel, or the content and what stands over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Panel,
    Content,
}

/// Where a key goes that the frame did not take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The frame's: Tab, `?`, `c`, or a key of the help.
    Taken,
    /// The box's, which is open.
    Box,
    Panel,
    Content,
}

/// What the frame needs to know of the screen to route a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Situation<'a> {
    /// Whether a box is open over the content.
    pub boxed: bool,
    /// Whether the focus is in a text field, where `c` and `?` are letters.
    pub typing: bool,
    /// The screen's help, which `?` shows.
    pub help: &'a str,
}

/// What the window shows, held by its owner.
pub struct View<'a> {
    pub bar: &'a Bar,
    pub panel: &'a Panel,
    pub content: &'a dyn Draw,
    /// A box over the content.
    pub boxed: Option<&'a dyn Draw>,
    /// The keys that do something now in what has the focus: the box, the panel or the content. It is
    /// asked once that is drawn: a text knows only then whether its end is in sight.
    pub hints: Box<dyn Fn() -> Vec<Hint> + 'a>,
    pub typing: bool,
    pub help: &'a str,
}

impl View<'_> {
    pub fn situation(&self) -> Situation<'_> {
        Situation {
            boxed: self.boxed.is_some(),
            typing: self.typing,
            help: self.help,
        }
    }
}

/// The zones of a window (DESIGN.md, Layout & Spacing), each where it is drawn, if it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Zones {
    /// Below 60×18: only the sentence.
    pub too_small: bool,
    pub bar: Rect,
    pub panel: Option<Rect>,
    /// The panel's divider, down the rows between the bar and the keys.
    pub boundary: Option<Rect>,
    pub content: Option<Rect>,
    pub keys: Rect,
}

/// The window's state: its look, where the focus is, whether the panel is hidden, and the help.
#[derive(Debug)]
pub struct Frame {
    look: Look,
    data: DataDir,
    focus: Focus,
    panel_hidden: bool,
    help: Option<Page>,
    /// The window's size when it was last drawn.
    size: Cell<(u16, u16)>,
}

impl Frame {
    /// With `look`, whose colors `data`'s `settings.json` keeps; the focus in the panel.
    pub fn new(look: Look, data: DataDir) -> Self {
        Self {
            look,
            data,
            focus: Focus::Panel,
            panel_hidden: false,
            help: None,
            size: Cell::new(BESIDE),
        }
    }

    pub fn look(&self) -> Look {
        self.look
    }

    pub fn focus(&self) -> Focus {
        self.focus
    }

    pub fn panel_hidden(&self) -> bool {
        self.panel_hidden
    }

    pub fn help_open(&self) -> bool {
        self.help.is_some()
    }

    /// Whether the window, as it was last drawn, has no room for the panel beside the content.
    fn is_small(&self) -> bool {
        let (width, height) = self.size.get();
        width < BESIDE.0 || height < BESIDE.1
    }

    /// Whether the panel is in sight.
    pub fn panel_in_sight(&self) -> bool {
        if self.is_small() {
            self.focus == Focus::Panel
        } else {
            !self.panel_hidden
        }
    }

    /// The focus to the panel, which shows if it was hidden.
    pub fn to_panel(&mut self) {
        self.focus = Focus::Panel;
        self.panel_hidden = false;
    }

    pub fn to_content(&mut self) {
        self.focus = Focus::Content;
    }

    /// The help closed, for what opens by itself: it would cover it, and take its keys.
    pub fn close_help(&mut self) {
        self.help = None;
    }

    /// The panel hidden or shown: a live screen that needs the width starts with it hidden.
    pub fn hide_panel(&mut self, hidden: bool) {
        self.panel_hidden = hidden;
        if hidden && self.focus == Focus::Panel {
            self.focus = Focus::Content;
        }
    }

    /// Takes Tab, `?`, `c` and the help's keys, and says where any other goes. While the window is
    /// too small, as last drawn, it takes every key, which changes nothing (E03-REQ-78.33: nothing
    /// is lost while it waits).
    pub fn key(&mut self, event: &KeyEvent, now: Situation<'_>) -> Route {
        let (width, height) = self.size.get();
        if width < SMALLEST.0 || height < SMALLEST.1 {
            return Route::Taken;
        }
        let letter = written(event);
        if letter == Some('c') && (!now.typing || self.help.is_some()) {
            self.change_colors();
            return Route::Taken;
        }
        if let Some(help) = &mut self.help {
            if help.key(event) == Answer::Cancelled {
                self.help = None;
            }
            return Route::Taken;
        }
        if letter == Some('?') && !now.typing {
            self.help = Some(Page::new(tr("Help", &[]), now.help).entered());
            return Route::Taken;
        }
        if plain(event) == Some(KeyCode::Tab) {
            if !now.boxed {
                self.tab();
            }
            return Route::Taken;
        }
        match (now.boxed, self.focus) {
            (true, _) => Route::Box,
            (false, Focus::Panel) => Route::Panel,
            (false, Focus::Content) => Route::Content,
        }
    }

    /// E03-REQ-80.1: the other set of colors, kept in `settings.json`, or for this run only if it
    /// cannot be written, with no message (E03-REQ-80, E03-REQ-83).
    fn change_colors(&mut self) {
        let colors: Colors = self.look.colors.other();
        self.look.colors = colors;
        let _ = remember_colors(&self.data, colors);
    }

    /// E03-REQ-78.30: beside the content, the panel hides, and the focus that was in it goes to the
    /// content, or it shows, and the focus stays; in a small window, the panel alone, with the focus
    /// and no longer hidden, or back to the content.
    fn tab(&mut self) {
        if self.is_small() {
            match self.focus {
                Focus::Panel => self.focus = Focus::Content,
                Focus::Content => self.to_panel(),
            }
        } else if self.panel_hidden {
            self.panel_hidden = false;
        } else {
            self.hide_panel(true);
        }
    }

    /// Its zones in `area`.
    pub fn zones(&self, area: Rect) -> Zones {
        let (w, h) = (area.width, area.height);
        let mut zones = Zones {
            bar: Rect::new(area.x, area.y, w, 1.min(h)),
            keys: Rect::new(area.x, area.bottom().saturating_sub(1), w, 1.min(h)),
            ..Zones::default()
        };
        if w < SMALLEST.0 || h < SMALLEST.1 {
            zones.too_small = true;
            return zones;
        }
        let (x, y) = (area.x, area.y);
        if w >= BESIDE.0 && h >= BESIDE.1 {
            let rows = h - 4;
            if self.panel_hidden {
                zones.content = Some(Rect::new(x + 1, y + 2, w - 2, rows));
            } else {
                zones.panel = Some(Rect::new(x, y + 2, panel::WIDTH, rows));
                zones.boundary = Some(Rect::new(x + panel::WIDTH, y + 1, 1, h - 2));
                let left = panel::WIDTH + 2;
                zones.content = Some(Rect::new(x + left, y + 2, w - left - 1, rows));
            }
            return zones;
        }
        let alone = Rect::new(x, y + 1, w - 1, h - 2);
        match self.focus {
            Focus::Panel => zones.panel = Some(alone),
            Focus::Content => zones.content = Some(alone),
        }
        zones
    }

    /// Draws the window in `area`; where the terminal's cursor goes (E03-REQ-78.21).
    pub fn draw(&self, area: Rect, buf: &mut Buffer, view: &View<'_>) -> Option<Position> {
        let look = &self.look;
        paint(buf, area, look.style(Part::Plain));
        self.size.set((area.width, area.height));
        let zones = self.zones(area);
        if zones.too_small {
            too_small(area, buf, look);
            return None;
        }
        view.bar.draw(zones.bar, buf, look);
        if let Some(help) = &self.help {
            let page = Rect::new(area.x, area.y + 1, area.width - 1, area.height - 2);
            let cursor = help.draw(page, buf, look);
            let colors = [Hint::new("c", tr("colors", &[]))];
            let room = usize::from(zones.keys.width.saturating_sub(2));
            let text = keys::fitted(&help.hints(), &colors, None, room);
            keys::show(zones.keys, buf, &text, look);
            return cursor;
        }
        // (a box over it has the focus)
        let in_panel = self.focus == Focus::Panel && view.boxed.is_none();
        let mut cursor = None;
        if let Some(at) = zones.panel {
            cursor = view
                .panel
                .draw_as(at, buf, look, in_panel)
                .filter(|_| in_panel);
        }
        if let Some(at) = zones.boundary {
            panel::boundary(at, buf, look);
        }
        let mut room = zones.panel.unwrap_or_default();
        if let Some(at) = zones.content {
            let drawn = view.content.draw(at, buf, look);
            cursor = cursor.or(drawn.filter(|_| !in_panel));
            room = at;
        }
        if let Some(boxed) = view.boxed {
            let placed = boxes::place(room, boxed.size(room));
            cursor = boxed.draw(placed, buf, look);
        }
        let room = usize::from(zones.keys.width.saturating_sub(2));
        keys::show(zones.keys, buf, &self.keys(view, room), look);
        cursor
    }

    /// The keys row: those of what has the focus, then Tab with no box open, and `c` and `?` out of
    /// a text field (E03-REQ-78.22).
    pub fn hints(&self, view: &View<'_>) -> Vec<Hint> {
        let (leave, help) = Self::frame_keys(view);
        let mut hints = (view.hints)();
        hints.extend(leave);
        hints.extend(help);
        hints
    }

    /// The keys row's text in `room` columns: where it does not fit, `c` leaves first, then Tab;
    /// `?` stays, and the keys of the focus are cut with `…` before it (picture 13).
    pub fn keys(&self, view: &View<'_>, room: usize) -> String {
        let (leave, help) = Self::frame_keys(view);
        keys::fitted(&(view.hints)(), &leave, help.as_ref(), room)
    }

    /// The frame's keys that act now: Tab, if the panel has sections, and `c`, which leave a row
    /// too narrow, and `?`.
    fn frame_keys(view: &View<'_>) -> (Vec<Hint>, Option<Hint>) {
        let mut leave = Vec::new();
        if view.boxed.is_none() && !view.panel.sections().is_empty() {
            leave.push(Hint::new(TAB, tr("panel", &[])));
        }
        if view.typing {
            return (leave, None);
        }
        leave.push(Hint::new("c", tr("colors", &[])));
        (leave, Some(Hint::new("?", tr("help", &[]))))
    }

    /// Draws the window on a terminal's frame, and puts its cursor.
    pub fn render(&self, screen: &mut ratatui::Frame<'_>, view: &View<'_>) {
        let area = screen.area();
        if let Some(cursor) = self.draw(area, screen.buffer_mut(), view) {
            screen.set_cursor_position(cursor);
        }
    }
}

/// The sentence of a window below 60×18, wrapped to it.
fn too_small(area: Rect, buf: &mut Buffer, look: &Look) {
    let (columns, rows) = (SMALLEST.0.to_string(), SMALLEST.1.to_string());
    let values = [("columns", Arg::Str(&columns)), ("rows", Arg::Str(&rows))];
    let text = tr(
        "This window is too small: make it at least {columns}×{rows}.",
        &values,
    );
    let room = area.width.saturating_sub(2).max(1);
    let lines = wrap(&text, usize::from(room));
    let x = area.x + u16::from(area.width > 2);
    for (line, y) in lines.iter().zip(area.y..area.bottom()) {
        put(buf, (x, y), line, room, look.style(Part::Plain), look);
    }
}
