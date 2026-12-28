//! How a form is drawn: as a list of lines (its heading, its text, each field with what is said of it,
//! what names no field, the buttons, the help), so that a long text wraps and all of it scrolls with
//! the focus.

use std::ops::Range;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::prompt::Kind as Takes;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};

use super::{FIELD, Form, Input, Spot, Told};
use crate::ui::boxes;
use crate::ui::glyphs;
use crate::ui::heading::Heading;
use crate::ui::help;
use crate::ui::list::LABEL;
use crate::ui::text::{paint, put, width, wrap};
use crate::ui::theme::{Kind, Look, Part};
use crate::ui::valuebox;
use crate::ui::widget::{Draw, columns};

/// The least rows above the help line.
const ABOVE_HELP: u16 = 5;

/// A line of the form.
enum Line {
    Blank,
    Heading,
    Text(String, Part),
    /// The value of a field, with its label and what is said of it when they fit in the row.
    Value {
        field: usize,
        label: bool,
        beside: Option<String>,
    },
    Buttons,
}

impl Form {
    /// The labels' column in a row of `text` columns: what the longest needs, from
    /// `{spacing.label}` to half of the row; none in a value box, whose label is above its value.
    fn labels(&self, text: u16) -> u16 {
        if self.is_box() {
            return 0;
        }
        let labels = self.form.fields.iter().map(|field| width(&field.label));
        let longest = labels.max().unwrap_or(0);
        columns((longest + 2).max(LABEL).min(usize::from(text) / 2))
    }

    /// The columns of a field's value in a row of `text` columns.
    fn value_width(&self, text: u16) -> u16 {
        if self.is_box() {
            text
        } else {
            FIELD.min(text.saturating_sub(self.labels(text)))
        }
    }

    /// Where what is said of a field goes beside it, from the row's start, in a row of `text` columns.
    fn beside(&self, text: u16) -> u16 {
        self.labels(text) + self.value_width(text) + 2
    }

    /// What is said of a field: its errors or, with none, the reason that it started with.
    fn said(&self, i: usize) -> Vec<String> {
        let Some(Told { reason, errors }) = self.told.get(i) else {
            return Vec::new();
        };
        let said = if errors.is_empty() {
            reason.as_slice()
        } else {
            errors.as_slice()
        };
        said.iter()
            .map(|said| format!("{} {said}", glyphs::WRONG))
            .collect()
    }

    /// Its lines in rows of `text` columns, and those of what has the focus. `title` is the room of its
    /// title: one that does not fit there is whole in the first lines.
    fn lines(&self, text: u16, title: u16) -> (Vec<Line>, Range<usize>) {
        let (form, across) = (&*self.form, usize::from(text));
        let paragraph = |said: &str, part: Part| {
            let lines = wrap(said, across).into_iter();
            lines.map(move |line| Line::Text(line, part))
        };
        let mut lines = Vec::new();
        if !form.title.is_empty() {
            if !self.is_box() {
                lines.push(Line::Heading);
            }
            if width(&form.title) > usize::from(title) {
                lines.extend(paragraph(&form.title, Part::Heading));
            }
            if !lines.is_empty() {
                lines.push(Line::Blank);
            }
        }
        if !form.text.is_empty() {
            lines.extend(paragraph(&form.text, Part::Plain));
            lines.push(Line::Blank);
        }
        let mut focus = 0..0;
        for field in self.in_sight() {
            let start = lines.len();
            self.field_lines(field, text, &mut lines);
            if self.spot == Spot::Field(field) {
                focus = start..lines.len();
            }
            if self.is_box() || matches!(lines.last(), Some(Line::Value { .. })) {
                lines.push(Line::Blank);
            }
        }
        for note in &self.notes {
            lines.extend(paragraph(&format!("{} {note}", glyphs::WRONG), Part::Wrong));
        }
        if !self.notes.is_empty() {
            // (in sight with the last field, from which Enter accepts, as with the buttons)
            if self.focused_field() == self.in_sight().last().copied() {
                focus.end = lines.len();
            }
            lines.push(Line::Blank);
        }
        let buttons = lines.len();
        lines.push(Line::Buttons);
        if self.is_box() && !self.help().is_empty() {
            lines.push(Line::Blank);
            lines.extend(paragraph(self.help(), Part::Plain));
        }
        if self.spot == Spot::Buttons {
            focus = buttons..lines.len();
        }
        (lines, focus)
    }

    /// The label of field `i`, its value and what is said of it.
    fn field_lines(&self, i: usize, text: u16, lines: &mut Vec<Line>) {
        let across = usize::from(text);
        let label = self.form.fields.get(i).map_or("", |field| &field.label);
        let fits = width(label) + 2 <= usize::from(self.labels(text));
        // (a value box may have its label as its title)
        let titled = self.is_box() && label == self.form.title;
        if !fits && !titled && !label.is_empty() {
            let above = wrap(label, across).into_iter();
            lines.extend(above.map(|line| Line::Text(line, Part::Muted)));
        }
        let mut said = self.said(i);
        let room = usize::from(text.saturating_sub(self.beside(text)));
        let one = said.len() == 1 && !said[0].contains('\n') && width(&said[0]) <= room;
        let beside = if one && !self.is_box() {
            said.pop()
        } else {
            None
        };
        lines.push(Line::Value {
            field: i,
            label: fits,
            beside,
        });
        for said in said {
            let under = wrap(&said, across).into_iter();
            lines.extend(under.map(|line| Line::Text(line, Part::Wrong)));
        }
    }

    /// The help of the field with the focus or, with the focus on the buttons, of the last one.
    fn help(&self) -> &str {
        let field = self.focused_field().or(self.in_sight().last().copied());
        let field = field.and_then(|i| self.form.fields.get(i));
        field.map_or("", |field| &field.help)
    }

    /// Whether some field has a help, which takes its place then.
    fn has_help(&self) -> bool {
        self.form.fields.iter().any(|field| !field.help.is_empty())
    }

    /// Draws a line in its row.
    fn draw_line(&self, line: &Line, row: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let (at, text) = ((row.x, row.y), row.width);
        match line {
            Line::Blank => None,
            Line::Heading => Heading::new(self.form.title.clone()).draw(row, buf, look),
            Line::Text(line, part) => {
                put(buf, at, line, text, look.style(*part), look);
                None
            }
            Line::Buttons => {
                let focused = self.spot == Spot::Buttons;
                self.buttons.draw(row, buf, focused, look)
            }
            Line::Value {
                field: i,
                label,
                beside,
            } => {
                let labels = self.labels(text);
                if *label {
                    let label = self.form.fields.get(*i).map_or("", |field| &field.label);
                    let room = labels.saturating_sub(2);
                    put(buf, at, label, room, look.style(Part::Muted), look);
                }
                if let Some(said) = beside {
                    let from = self.beside(text);
                    let room = text.saturating_sub(from);
                    let style = look.style(Part::Wrong);
                    put(buf, (row.x + from, row.y), said, room, style, look);
                }
                let value = Rect::new(row.x + labels, row.y, self.value_width(text), 1);
                self.draw_value(*i, value, buf, look)
            }
        }
    }

    fn draw_value(&self, i: usize, at: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let focused = self.spot == Spot::Field(i) && self.list.is_none();
        let (kind, input) = (&self.form.fields.get(i)?.kind, self.inputs.get(i)?);
        let chosen = match (input, kind) {
            (Input::Text(field), _) => return field.draw_value(at, buf, focused, look),
            (Input::Row(row), Takes::OneOf { rows, .. }) => rows.get(*row).cloned(),
            (Input::Is(true), _) => Some(tr("Yes", &[])),
            _ => Some(tr("No", &[])),
        };
        let part = if focused {
            Part::Focused
        } else {
            Part::Resting
        };
        let style = look.style(part);
        paint(buf, at, style);
        let room = at.width.saturating_sub(2);
        let chosen = chosen.unwrap_or_default();
        put(buf, (at.x + 1, at.y), &chosen, room, style, look);
        focused.then(|| Position::new(at.x + 1, at.y))
    }

    /// Draws its lines in `area`, scrolled if they do not fit: from its column `x`.
    fn draw_lines(&self, area: Rect, x: u16, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let across = area.width.saturating_sub(x);
        let title = across.saturating_sub(if self.is_box() { 2 } else { 4 });
        let (mut lines, mut focus) = self.lines(across, title);
        let mut text = across;
        if lines.len() > usize::from(area.height) {
            text = across.saturating_sub(2);
            (lines, focus) = self.lines(text, title.saturating_sub(2));
        }
        let all = |place: Rect, buf: &mut Buffer| {
            let mut cursor = None;
            for (line, y) in lines.iter().zip(place.y..) {
                let row = Rect::new(place.x + x, y, text, 1);
                cursor = cursor.or(self.draw_line(line, row, buf, look));
            }
            cursor
        };
        self.tall
            .draw(area, x, buf, look, (lines.len(), focus), all)
    }

    /// The columns and rows inside its box, in a `room` of those.
    fn inside(&self, room: (u16, u16)) -> (u16, u16) {
        let form = &*self.form;
        let label = form.fields.first().map_or("", |field| &field.label);
        let texts = [form.text.as_str(), label, self.help()];
        let lines = texts
            .iter()
            .flat_map(|text| wrap(text, usize::from(valuebox::MOST)));
        let longest = lines.map(|line| width(&line)).max().unwrap_or(0);
        let titled = (width(&form.title) + 4).min(usize::from(valuebox::MOST));
        let across = columns(longest.max(titled).max(self.buttons.width()));
        let across = across.max(valuebox::INSIDE).min(room.0);
        let (lines, _) = self.lines(across, across.saturating_sub(2));
        (across, columns(lines.len()).min(room.1))
    }
}

impl Draw for Form {
    /// Its lines: a value box, or the content's place, over the help line of its field, if any has one.
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        if self.is_box() {
            let inside = boxes::draw(area, buf, &self.form.title, Kind::Plain, look);
            if inside.is_empty() {
                return None;
            }
            return self.draw_lines(inside, 0, buf, look);
        }
        paint(buf, area, look.style(Part::Plain));
        if area.height == 0 || area.width < 4 {
            return None;
        }
        if !self.has_help() {
            return self.draw_lines(area, 1, buf, look);
        }
        let (above, below) = help::split(area, self.help(), ABOVE_HELP);
        help::draw(below, buf, self.help(), look);
        self.draw_lines(above, 1, buf, look)
    }

    fn size(&self, room: Rect) -> (u16, u16) {
        if !self.is_box() {
            return (room.width, room.height);
        }
        let room = (
            room.width.saturating_sub(2 * boxes::EDGE),
            room.height.saturating_sub(2 * boxes::EDGE),
        );
        boxes::outer(self.inside(room))
    }
}
