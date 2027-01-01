//! The interface's ground (E03's story 2; AD-53, AD-54): what every screen is drawn with. `app` draws
//! with it, and answers the questions of the flows through it.
//!
//! Each module imports only from those above it in this list, and none from this one:
//!
//! - `terminal`: the screen of the program's own, which its guard leaves at any end (AD-53).
//! - `glyphs`: every symbol drawn, the text console's fallback and how it is told (AD-54);
//!   `theme`: the colors, in both sets and at both depths, and only there. `text`: a text of the
//!   antenna or of the catalog made drawable, cut and wrapped, and drawn through `glyphs`.
//! - `widget`: what every widget shares: its answer to a key, the keys that it gives the keys row,
//!   and its drawing.
//! - The widgets (EXPERIENCE.md, Component Patterns): `heading`, `scroll` (the scroll mark),
//!   `meter`, `keys` (the keys row), `help` (the help line), `still` (a text, or what is under way, in
//!   a group of a list), `list` (rows, with columns or labels, or in groups), `field` (a text or a
//!   password), `buttons`, `boxes` (a box over the content), `valuebox` (a list in a box), `form`
//!   (C17's, also as a value box), `notice` (a notice and a confirmation, also as a page), `progress`,
//!   `page`, `tabs`, `said` (what is said of old data), `figure` (signals to read from afar), `sheet`
//!   (groups of rows of data). `asked` is a question of a flow (AD-51), drawn with them, with where its
//!   answer goes.
//! - The window: `bar`, `panel`, and `frame`, which places them and takes Tab, `?` and `c`.
//!
//! A widget is a value with its drawing and, if it takes keys, its answer to each; it knows nothing
//! of an antenna (AD-54), only what a flow asks of it (C17).

pub mod asked;
pub mod bar;
pub mod boxes;
pub mod buttons;
pub mod field;
pub mod figure;
pub mod form;
pub mod frame;
pub mod glyphs;
pub mod heading;
pub mod help;
pub mod keys;
pub mod list;
pub mod meter;
pub mod notice;
pub mod page;
pub mod panel;
pub mod progress;
pub mod said;
pub mod scroll;
pub mod sheet;
pub mod still;
pub mod tabs;
pub mod terminal;
pub mod text;
pub mod theme;
pub mod valuebox;
pub mod widget;
