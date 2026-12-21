---
id: 2
type: story
title: "The interface's ground draws every screen's parts"
parent: epic-read-only-connection
covers: [E03-REQ-68, E03-REQ-69, E03-REQ-70, E03-REQ-71, E03-REQ-72, E03-REQ-73, E03-REQ-74, E03-REQ-75, E03-REQ-76, E03-REQ-77, E03-REQ-78, E03-REQ-79, E03-REQ-80, E03-REQ-81, E03-REQ-82, E03-REQ-83, E03-REQ-150]
okrs: [OKR-2, OKR-3]
invariants: [INV-3, INV-4, INV-5, INV-6, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, airos_tui/screens/ui.py, rust/crates/airos-tui-io/src/panic.rs, rust/crates/airos-tui-io/src/data.rs, rust/crates/airos-tui-io/src/recent.rs, rust/Cargo.toml, rust/airos-tui/Cargo.toml, rust/airos-tui/tests/modules.rs, rust/airos-tui/tests/catalog.rs, rust/crates/airos-tui-catalog/locales/es.json, rust/RULES.md, docs/design.md]
after: [1]
refined: true
hitl: true
risk: high
---

# The interface's ground draws every screen's parts

## Description

On story 1's rules for `ui/`, the terminal, the colors, the glyphs with their console fallback, the widgets, the bar, the panel and the window's frame draw at every window size in both languages, and the colors are remembered. Story 10 drives them through the channel, and the sections of stories 11 to 15 are made of them. The maintainer's step: approving, before the commit, each new text that neither the Python's catalog nor the `ux-epic`'s table has.

## Requirements

The terminal (AD-53):

- **E03-REQ-68 — Its own terminal:** The program shall never call `ratatui::init`, `ratatui::run` or `ratatui::restore`.
- **E03-REQ-69 — The terminal left:** WHEN the program ends or panics, a guard's `Drop` shall leave raw mode and the alternate screen.
- **E03-REQ-69.1 — A caught panic:** IF a panic is caught while the guard lives, THEN the terminal shall stay in raw mode and on the alternate screen.
- **E03-REQ-70 — One panic hook:** The program shall have one panic hook, `airos-tui-io::panic`'s, which writes `last-error.txt` and nothing on the screen.
- **E03-REQ-71 — Nothing printed:** WHILE the screen is on, the program shall write nothing on standard output or standard error.

The look (AD-54):

- **E03-REQ-72 — The tokens:** `ui/theme.rs` shall hold DESIGN.md's tokens for both sets of colors, in 256 and in 16 colors.
- **E03-REQ-72.1 — The light set:** WHILE the colors are light, each widget shall take the `-light` token of each dark token that DESIGN.md names for it.
- **E03-REQ-72.2 — Its own surface:** Each cell that its component gives no background shall take `{colors.surface}`, never the terminal's own background.
- **E03-REQ-73 — Colors in one place:** No module but `ui/theme.rs` shall name a color.
- **E03-REQ-74 — Glyphs in one place:** Every symbol that a screen draws, and every drawn text, shall pass through `ui/glyphs.rs` and its fallback.
- **E03-REQ-74.1 — ratatui's own sets:** Each ratatui widget shall take its borders and symbols from `ui/glyphs.rs`, never from ratatui's own sets.
- **E03-REQ-75 — The fallback:** The fallback shall be on when `TERM` starts with `linux`, or tmux's `#{client_termname}` does.
- **E03-REQ-75.1 — Through tmux:** The program shall ask tmux for `#{client_termname}` only while `TMUX` is set, as the Python's `linux_console`.
- **E03-REQ-75.2 — The table:** WHILE the fallback is on, `ui/glyphs.rs` shall draw each glyph of DESIGN.md's fallback column in its place.
- **E03-REQ-75.3 — No answer from tmux:** IF tmux cannot be run, or gives no answer in 3 s, THEN the fallback shall be off, as in the Python.
- **E03-REQ-76 — 16 colors:** The program shall use the 16 colors with the fallback, or when `available_color_count()` gives fewer than 256.
- **E03-REQ-77 — NUL:** The program shall drop each NUL of a text of the antenna.
- **E03-REQ-77.1 — Tab:** The program shall draw each tab of a text of the antenna as a space.
- **E03-REQ-77.2 — Other control characters:** The program shall draw U+0001 to U+001F, U+007F and U+0080 to U+009F as `?`, but for tab and line ends.
- **E03-REQ-77.3 — Line ends in a paragraph:** In a paragraph, the program shall end the line at a line feed, taking `\r\n` as one line end.
- **E03-REQ-77.4 — Line ends in a row:** In a row, the program shall draw a line feed and a carriage return as `?`.

The widgets, the bar, the panel and the frame (AD-54; EXPERIENCE.md#component-patterns):

- **E03-REQ-78 — Screens tested:** Each widget, the bar, the panel and the frame shall have `TestBackend` tests at 98×30, 80×22 and 60×18, in both languages and color sets.
- **E03-REQ-78.1 — Keys:** Each widget shall answer the keys that EXPERIENCE.md#interaction-primitives gives its focus.
- **E03-REQ-78.2 — What it gives back:** Each widget shall give back what EXPERIENCE.md's table "What each widget gives back" says.
- **E03-REQ-78.3 — Anatomy:** Each widget shall draw the anatomy that DESIGN.md#components gives its component.
- **E03-REQ-78.4 — Behavior:** Each widget shall behave as its row of EXPERIENCE.md#component-patterns says, but for what this story leaves out.
- **E03-REQ-78.5 — A cut text:** WHEN a text is wider than its place, the widget shall cut it with `…` in its last column.
- **E03-REQ-78.6 — A wrapped text:** A paragraph shall wrap between words to its width, splitting only a word wider than that.
- **E03-REQ-78.7 — A row on one line:** A row of a list shall take one line, cutting with `…` its value, and a label longer than its column.
- **E03-REQ-78.8 — The labels' column:** The values of a list shall start in one column, its labels taking what the longest needs, from `{spacing.label}` to half the row.
- **E03-REQ-78.9 — The help line:** The help line shall show the focused row whole, taking from the list the lines it needs.
- **E03-REQ-78.10 — The focus in sight:** WHILE the help line grows, the list shall keep its focused row in sight.
- **E03-REQ-78.11 — Columns:** A list with columns shall have a heading row in `{colors.muted}`.
- **E03-REQ-78.12 — Something left:** IF a list, a box or a page is taller than its place, THEN it shall show its scroll mark and what is left.
- **E03-REQ-78.13 — A page:** WHEN the user presses Enter on a page of data taller than its place, the page shall take the focus, to scroll.
- **E03-REQ-78.14 — A long notice:** IF a notice or a confirmation is taller than its place, THEN its widget shall take Enter as a page down until its end.
- **E03-REQ-78.15 — Its end seen:** WHEN the end of a long notice or confirmation was seen, its widget shall take Enter as a press of the focused button.
- **E03-REQ-78.16 — A form's errors:** A form shall show each field's error beside the field, or under it when it does not fit.
- **E03-REQ-78.17 — No values with an error:** WHILE a field of a form shows an error, "Accept" shall give no values.
- **E03-REQ-78.18 — A password:** A password field shall show `•` for each character written, and no value before.
- **E03-REQ-78.19 — The meter:** A meter shall draw `█` for its given share and `░` for the rest of its width.
- **E03-REQ-78.20 — Tabs that do not fit:** IF the tabs do not fit their row, THEN they shall become one: `← {view} ({n} of {count}) →`.
- **E03-REQ-78.21 — The cursor:** The terminal's cursor shall stand on the focused row, field or button.
- **E03-REQ-78.22 — The keys row:** The keys row shall show only the keys that do something at that moment.
- **E03-REQ-78.23 — The bar:** The bar shall show the device, model, firmware and address at its left, and a given signal at its right.
- **E03-REQ-78.24 — A narrow bar:** IF the bar does not fit, THEN it shall drop the model, then the firmware, then the signal.
- **E03-REQ-78.25 — The panel:** The panel shall show the sections that it is given, one per row, with one empty row between two groups.
- **E03-REQ-78.26 — No gap:** IF a section or a whole group is missing, THEN the panel shall leave no row for it.
- **E03-REQ-78.27 — The panel's focus:** WHILE the focus is in the content, the panel shall draw the open section as `{components.row-resting}`.
- **E03-REQ-78.28 — The frame:** From 80×22, the frame shall place the bar, panel, content, help and keys rows as DESIGN.md#layout--spacing says.
- **E03-REQ-78.29 — A small window:** Below 80×22 and from 60×18, the frame shall show the content or the panel alone, as EXPERIENCE.md#responsive--platform says.
- **E03-REQ-78.30 — Tab:** WHEN the user presses Tab with no box open, the frame shall hide or show the panel, moving the focus as EXPERIENCE.md#interaction-primitives says.
- **E03-REQ-78.31 — Help:** WHEN the user presses `?` outside a text field, the frame shall show the screen's help as a page that fills the window.
- **E03-REQ-78.32 — Back from help:** WHEN the user presses Esc in the help, the frame shall show again what was there, a box included.
- **E03-REQ-78.33 — Too small:** Below 60×18, the frame shall show one sentence that asks for a bigger window.
- **E03-REQ-78.34 — Nothing lost:** WHEN the window grows back to 60×18 or more, the frame shall draw what it held before, with the same focus.
- **E03-REQ-78.35 — New texts approved:** IF the maintainer has not approved each new text of this story, THEN the builder shall not mark this story done.
- **E03-REQ-79 — The console font:** A test shall check that every drawn symbol is in the console font, or in its fallback table (AD-15).

The colors remembered (AD-55, C20):

- **E03-REQ-80 — Colors remembered:** WHEN the user changes the colors, the program shall write `settings.json` as C20 says (INV-4, INV-5).
- **E03-REQ-80.1 — `c`:** WHEN the user presses `c` outside a text field, the frame shall change between the dark and the light colors.
- **E03-REQ-80.2 — Read at the start:** WHEN the program starts its interface, it shall take the colors from `settings.json`.
- **E03-REQ-81 — No settings:** IF `settings.json` is missing, unreadable or holds another `colors`, THEN the program shall use the dark colors, with no message.
- **E03-REQ-82 — Names kept:** The program shall keep the names of `settings.json` that it does not know.
- **E03-REQ-83 — Not written:** IF `settings.json` cannot be written, THEN the colors shall change for this run only, with no message.

Differences (E03-REQ-150):

- **E03-REQ-150 — Differences written:** The builder shall write in `docs/design.md` that the colors are remembered in `settings.json` (AD-55).
- **E03-REQ-150.1 — Control characters:** The builder shall write in `docs/design.md` that a control character of the antenna is drawn as `?`, and a tab as a space (AD-54).

## Invariants & Boundaries

- Binding invariants: `INV-3` (tests only on 127.0.0.0/8 or in namespaces), `INV-4` (`settings.json` is 0600), `INV-5` (the Python's files and formats unchanged), `INV-6` (ratatui linked, nothing to install), `INV-7` (no `unsafe`, clippy `-D warnings`), `INV-9` (every text through the catalog, in both languages).
- Must not change: what `airos-tui` with no options, `--discover` and `--active-scan` print, send and exit with (the interface opens with story 11, E03-REQ-96); what the Python program does; `recent.json`; the units and their recordings; the simulator.
- Out: the channel, the event loop, the `Prompt` of the interface and the 50 ms wait for keys (story 10); Program's rows (story 11); every section, its texts, its help and its states (stories 11 to 15); sparklines (13); the big figures and airView's charts (14); the filtered list and every state of a change (`*`, `before:`, the bar's alert), with E04.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-68, E03-REQ-70, E03-REQ-71, E03-REQ-73, E03-REQ-74.1 | The sources of `airos-tui` and `airos-tui-io`; planted copies | No `ratatui::init`, `run` or `restore`; one `set_hook`, in `airos-tui-io::panic`; no `print!`, `println!`, `eprint!`, `eprintln!` or `dbg!` in `ui/`; a color named, or ratatui's own border or symbol set used, outside `ui/theme.rs` or `ui/glyphs.rs`: fails and is named | `cargo test` (source check, planted copies) |
| E03-REQ-69, E03-REQ-69.1, E03-REQ-71 | In a pseudo-terminal of the test, a program of the tests enters the screen and: ends; catches a panic, then ends; panics uncaught | Raw and on the alternate screen after the caught panic; after each end, the terminal's settings as before entering, and `ESC[?1049l` after `ESC[?1049h`; nothing on stderr; `last-error.txt` holds the uncaught panic | `cargo test` (pseudo-terminal) |
| E03-REQ-72 to E03-REQ-72.2 | Each widget drawn dark and light, in 256 and in 16 colors | Each cell takes the DESIGN.md token of its component, or its `-light` one; each cell with no component background takes `{colors.surface}` | `cargo test` (`TestBackend`) |
| E03-REQ-74, E03-REQ-75.2, E03-REQ-79 | Every drawing of this story's tests, with the fallback on | Every symbol is in the console font's list, or is its fallback (`⚠` as `!`, `▓` as `#`, the sparkline's eighths as `_ ░ ▒ █`) | `cargo test` |
| E03-REQ-75 to E03-REQ-75.3 | `TERM=linux`; `TERM=xterm` with no `TMUX`; `TMUX` set and tmux answering `linux`, `xterm-256color`, nothing for 3 s, or missing | On; off, tmux never asked; on; off; off; off | `cargo test` (given environment) |
| E03-REQ-76 | `TERM=xterm` and no `COLORTERM`; `xterm-256color`; `tmux-256color`; the fallback on with 256 | 16, 256, 256, 16 colors | `cargo test` (child process with its own environment) |
| E03-REQ-77 to E03-REQ-77.4 | `a\0b\tc\x01d\x7fe\u{85}f`, then `l1\r\nl2\nl3` in a paragraph and in a row | `ab c?d?e?f`; three lines in the paragraph; `l1??l2?l3` in the row | `cargo test` |
| E03-REQ-78 to E03-REQ-78.22 | Each widget at 98×30, 80×22 and 60×18, English and Spanish, dark and light, with its keys | Its DESIGN.md anatomy and its EXPERIENCE.md behavior; texts cut with `…`, never past their place; values in one column, labels from 22 columns to half the row | `cargo test` (`TestBackend`) |
| E03-REQ-78.23, E03-REQ-78.24 | The bar with device, model, firmware, address and signal, at 98, 80 and 60 columns | Every part at 98; narrower, only what does not fit leaves, in that order; at 60, picture 13's device and address | `cargo test` (`TestBackend`) |
| E03-REQ-78.25 to E03-REQ-78.27 | Three groups of sections; one section missing; one group empty; the focus in the content | One empty row between groups; no row for what is missing; the open section resting | `cargo test` (`TestBackend`) |
| E03-REQ-78.28 to E03-REQ-78.34 | The frame at 98×30, 80×22, 79×30, 98×21, 60×18, 59×30, 98×17 and 59×17; Tab from the panel; `?` over a box, then Esc; back to 98×30 | Its zones from 80×22; the panel alone or the content alone below; the sentence below 60×18; Tab hides the panel and moves the focus to the content; the help fills the window, Esc shows the box again; the same drawing and focus at 98×30 | `cargo test` (`TestBackend`) |
| E03-REQ-78.35 | Each text that neither the Python's catalog nor the `ux-epic`'s table has | The maintainer approved its English and its Spanish before the commit | Review |
| E03-REQ-80 to E03-REQ-80.2, E03-REQ-82 | `c` with `settings.json` holding `{"colors": "dark", "other": "kept ñ"}` | The colors turn light; the file holds `colors: light` and `other`, indent 1, `ñ` as it is, mode 0600; the next start is light | `cargo test` (Data folder of the test) |
| E03-REQ-81 | No file; `{"colors": "blue"}`; `[1]`; text that is no JSON; a folder in its place | Dark each time; nothing written on the screen | `cargo test` |
| E03-REQ-83 | A Data folder that cannot be written; `c` | The colors change; no message; no file | `cargo test` |
| E03-REQ-150, E03-REQ-150.1 | `docs/design.md`, "Where the Rust program differs from the Python one" | Both differences are there | Review |
| OKR-2, OKR-3 | `rust/airos-tui/Cargo.toml`; `cargo tree -i crossterm --locked` | ratatui 0.30.2 with no default features and with `crossterm`; one crossterm, 0.29.0, reached only through ratatui | CLI |
| Must not change | With `AIROS_TUI_BIN` on the debug build: `tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`; `tests/compare_programs.py`, `tests/compare_journals.py`, `tests/compare_random.py`; the battery `tests/run.py --e2e`; the release's build on both targets | Exit 0; CI's `rust` job and the release's "Build and prove" pass | CLI, CI |

Verify: `cargo test -p airos-tui` draws each widget, the bar, the panel and the frame from 98×30 down to 59×17, in both languages and both sets of colors; a program in a pseudo-terminal leaves its settings and the main screen as they were after a panic; `settings.json` keeps the light colors and a name it does not know.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-68 to E03-REQ-83, E03-REQ-150), Notes
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, AD-15 (the widgets of E03)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, AD-53, AD-54, AD-55, Stack, Spine impact and deferred (Differences with the Python)
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, data_folder (C20)
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, Colors, Typography (Glyphs), Layout & Spacing, Components
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, Component Patterns, Texts that do not fit, Interaction Primitives, Accessibility Floor, Responsive & Platform
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, pictures 2 and 13
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, Screens and IA (the panel of E03's 0.x), Component and visual deltas, Microcopy and accessibility
- python — airos_tui/screens/ui.py, `linux_console`, `CONSOLE_GLYPHS`, `_clean`
- rules — AGENTS.md, Running and verifying (what to run after a change in the Rust `airos-tui`)

## Notes

- Decision: 2026-12-21 (the maintainer) — This story builds the shared widgets: heading, rows and lists with a column heading row, field, password field, form, value box, confirmation, notice, progress, page, tabs, help line, keys row, scroll mark and meter; and the bar and the panel. Sparklines (13), the big figures and airView's charts (14) come with their sections; the filtered list and the states of a change, with E04.
- Decision: 2026-12-21 (the maintainer) — This story draws the window's frame and the sentence of a window below 60×18. Story 10 decides when to draw.
- Decision: 2026-12-21 (the maintainer) — The page of data and the `?` key, which shows the help that it is given as a page over the window, are this story's. Each section's help text comes with its section.
- Decision: 2026-12-21 (the maintainer) — The panel puts one empty row between two groups of sections, as the system's picture 2; E03's groups are those of the `ux-epic`'s panel (Status to airView; Tools; Program).
- Decision: 2026-12-21 (the maintainer) — A text that neither the Python's catalog nor the `ux-epic`'s table has (the keys row's words, which the pictures give in Spanish; the sentence of a window too small; a button) is proposed by the builder in English and Spanish, and the maintainer approves it before the commit: `hitl: true`.
- Decision: 2026-12-21 (the maintainer) — High risk. The check beyond the criteria: at 98×30 the frame's zones fall in the columns of the system's picture 2 (the bar in row 1, the panel's 18 columns with its divider and one empty column, 77 of content, the keys in the last row).
- Decision: 2026-12-21 (the maintainer) — The console font's characters are kept in the repository as a list read from `console-setup`'s Terminus 28×14, naming its file, so the test needs no font where it runs.
- Decision: 2026-12-21 (the maintainer) — A test that needs `TERM`, `TMUX` or `COLORTERM` gives them to a child process, or to a function as values; no test changes its own process's environment (INV-7).
- Decision: 2026-12-21 (the maintainer) — The terminal is tested in a pseudo-terminal of the test (`rustix`'s `pty` and `termios`), not in tmux: CI's `rust` job, where `cargo test` runs, has no tmux.
- Decision: 2026-12-21 (the maintainer) — When the keys row does not fit, `c` leaves first, then `Tab`; `?` never leaves; then the focus's keys are cut with `…`, `?` whole at the end, as picture 13.
- `rust/Cargo.lock` already holds two `windows-sys` (0.52.0 and 0.61.2), which this story does not touch.
- The 16 colors on a real text console are the epic's open question, which the maintainer answers with E03's first binary, not this story.
