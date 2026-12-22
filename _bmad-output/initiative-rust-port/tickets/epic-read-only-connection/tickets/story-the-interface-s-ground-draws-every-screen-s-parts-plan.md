---
title: "The interface's ground draws every screen's parts"
type: feature
ticket: '2'
created: '2026-12-21'
status: done
baseline_revision: 'ecdea963af202d84cd115f98040ba8da6d011e51'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-interface-s-ground-draws-every-screen-s-parts.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, airos_tui/screens/ui.py, rust/crates/airos-tui-io/src/recent.rs, rust/crates/airos-tui-io/src/data.rs, rust/airos-tui/tests/modules.rs, rust/airos-tui/tests/cli.rs, rust/RULES.md, docs/design.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, rust/crates/airos-tui-io/src/panic.rs, rust/Cargo.toml, rust/airos-tui/Cargo.toml, rust/airos-tui/tests/catalog.rs, rust/crates/airos-tui-catalog/locales/es.json]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-68, E03-REQ-69, E03-REQ-70, E03-REQ-71, E03-REQ-72, E03-REQ-73, E03-REQ-74, E03-REQ-75, E03-REQ-76, E03-REQ-77, E03-REQ-78, E03-REQ-79, E03-REQ-80, E03-REQ-81, E03-REQ-82, E03-REQ-83, E03-REQ-150; INV-3, INV-4, INV-5, INV-6, INV-7, INV-9; OKR-2, OKR-3

**Problem:** The Rust program has no interface: no terminal of its own, no look, no widget. Stories 10 to 15 need them, drawn and tested at every size, in both languages and color sets.

**Approach:** Add ratatui 0.30.2 (crossterm only) to `airos-tui`, and a `ui/` module: the terminal's guard, the theme, the glyphs with the console's fallback, the text's cleaning, cutting and wrapping, the shared widgets, the bar, the panel and the frame; and `settings.json` in `airos-tui-io`, beside `recent.rs`. Each is proved with `TestBackend` and source checks; nothing calls `ui/` yet (story 11 opens it).

## Boundaries & Constraints

**Always:** INV-3, INV-4 (`settings.json` 0600), INV-5 (no file of the Python changes), INV-6, INV-7 (no `unsafe`; no test calls `set_var`), INV-9 (every text through `tr()`/`n_()`; a text only the Rust has goes only in `airos-tui-catalog`'s `es.json`). `airos-tui` with no options, `--discover` and `--active-scan` print, send and exit as before. The story's Decisions of 2026-12-21 hold: the widget set, the frame, the page and `?`, one empty row between the panel's groups, the font list from `Uni2-Terminus28x14.psf.gz`, environment only as values or in a child process. The terminal is tested in a pseudo-terminal of the test (`rustix` with `pty` and `termios`, a dev-dependency), not in tmux: CI's `rust` job has none (the maintainer, 2026-12-21). When the keys row does not fit, `c` leaves first, then `Tab`; `?` never leaves; then the focus's keys are cut with `…`, `?` whole at the end, as picture 13 (the maintainer, 2026-12-21). Before the commit, the maintainer approves each new text that neither the Python's catalog nor the `ux-epic`'s table has (E03-REQ-78.35).

**Never:** call `ui/` from `main` or open the interface (story 11, E03-REQ-96); the channel, the event loop, the 50 ms wait, the interface's `Prompt` (story 10); Program's rows, any section, its texts, help or states (stories 11 to 15); sparklines (13); big figures, airView's charts (14); the filtered list and the states of a change (E04); `ratatui::init`, `run`, `restore`, `DefaultTerminal`; a second panic hook; any color, border set or symbol outside `ui/theme.rs` and `ui/glyphs.rs`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E03-REQ-69, E03-REQ-69.1, E03-REQ-71 | The terminal | A child process enters the screen and: ends; catches a panic, then ends; panics uncaught | Raw and alternate after the caught one; after each end, the terminal's settings as before and `ESC[?1049l` after `ESC[?1049h`; stderr empty; `last-error.txt` has the uncaught panic | The guard's `Drop` runs on unwind |
| E03-REQ-68, E03-REQ-70, E03-REQ-71, E03-REQ-73, E03-REQ-74.1 | Sources | `airos-tui` and `airos-tui-io`; planted copies | No `ratatui::init/run/restore`; `set_hook` only in `airos-tui-io::panic`; no `print!`, `println!`, `eprint!`, `eprintln!`, `dbg!` in `ui/`; a color, `symbols` or a border set outside `ui/theme.rs`/`ui/glyphs.rs` fails, named | — |
| E03-REQ-72, E03-REQ-72.1, E03-REQ-72.2 | Tokens | Each widget, dark and light, 256 and 16 | DESIGN.md's token of each component, or its `-light`; `{colors.surface}` where no component background | — |
| E03-REQ-74, E03-REQ-75.2, E03-REQ-79 | Font | Every drawing of the tests, fallback on | Every symbol in the font list or the fallback; `⚠`→`!`, `▓`→`#`, `▁▂`→`_`, `▃▄`→`░`, `▅▆`→`▒`, `▇`→`█` | — |
| E03-REQ-75, E03-REQ-75.1, E03-REQ-75.2, E03-REQ-75.3 | Fallback | `TERM=linux`; `xterm`, no `TMUX`; `TMUX` with tmux saying `linux`, `xterm-256color`, nothing in 3 s, missing | On; off, tmux not asked; on; off; off; off | tmux's failure is off, silently |
| E03-REQ-76 | Depth | Child with `TERM=xterm`, no `COLORTERM`; `xterm-256color`; `tmux-256color`; fallback on with 256 | 16, 256, 256, 16 | — |
| E03-REQ-77, E03-REQ-77.1 to E03-REQ-77.4 | Antenna text | `a\0b\tc\x01d\x7fe\u{85}f`; `l1\r\nl2\nl3` | `ab c?d?e?f`; 3 lines in a paragraph; `l1??l2?l3` in a row | — |
| E03-REQ-78, E03-REQ-78.1 to E03-REQ-78.22 | Widgets | Each at 98×30, 80×22, 60×18; en, es; dark, light; its keys | DESIGN.md anatomy; EXPERIENCE.md behavior and keys; what it gives back; `…` cuts; labels from 22 columns to half the row | Esc gives cancelled, nothing changed |
| E03-REQ-78.23, E03-REQ-78.24 | Bar | Device, model, firmware, address, signal at 98, 80, 60 | All at 98; then model, firmware, signal leave; at 60, device and address | — |
| E03-REQ-78.25, E03-REQ-78.26, E03-REQ-78.27 | Panel | Three groups; a section missing; a group empty; focus in content | One empty row between groups; no row for what is missing; the open section resting | — |
| E03-REQ-78.28 to E03-REQ-78.34, E03-REQ-80.1 | Frame | 98×30, 80×22, 79×30, 98×21, 60×18, 59×30, 98×17, 59×17; Tab from the panel; `?` over a box, Esc; back to 98×30 | Zones from 80×22; content or panel alone below; the sentence below 60×18; Tab hides and focuses the content; help fills, Esc shows the box; same drawing and focus at 98×30 | Nothing lost while too small |
| Risk check | Frame at 98×30 | — | Bar row 1; panel 18 columns, divider, one empty; 77 of content; keys last row: picture 2's columns | — |
| E03-REQ-80, E03-REQ-80.2, E03-REQ-81, E03-REQ-82, E03-REQ-83 | Colors | `c` with `{"colors":"dark","other":"kept ñ"}`; no file; `"blue"`; `[1]`; not JSON; a folder; a Data folder that cannot be written | Light, file with `light` and `other`, indent 1, `ñ`, 0600, next start light; dark ×5; light this run, no file | No message in any case |
| E03-REQ-150, E03-REQ-150.1 | Differences | `docs/design.md` | `settings.json`; control characters as `?`, tab as space | — |
| OKR-2, OKR-3 | Footprint | `rust/airos-tui/Cargo.toml`; `cargo tree -i crossterm` | ratatui 0.30.2, no default features, `crossterm`; one crossterm, 0.29.0, through ratatui | — |

</frozen-after-approval>

## Code Map

- `rust/airos-tui/Cargo.toml`, `rust/Cargo.lock` -- ratatui not there (read). `ratatui = { version = "0.30.2", default-features = false, features = ["crossterm"] }` gives `ratatui::crossterm`, `backend::{CrosstermBackend, TestBackend}` (registry `ratatui-0.30.2/src/lib.rs:482-507`). About 40 new packages, all in `~/.cargo/registry/src` (subagent's read of their manifests): `cargo update -p … --offline` works. crossterm 0.29.0 comes with its default features (`events`).
- `ratatui-0.30.2/src/init.rs:365-398` -- `init` sets a panic hook: never use it. Enter/leave by hand: `crossterm::terminal::{enable_raw_mode, disable_raw_mode, EnterAlternateScreen (ESC[?1049h), LeaveAlternateScreen (ESC[?1049l)}`.
- `ratatui-core-0.1.2/src/buffer/buffer.rs:351` -- `set_stringn` drops a grapheme with a control character: clean before drawing.
- `ratatui-widgets` -- `Block::border_set` (`block.rs:626`, else `line::NORMAL`); `Scrollbar::symbols` (`:371`); `Tabs::divider` (`:277`); `List`/`Table::highlight_symbol`; `Gauge` always draws `█` with no setter (`gauge.rs:200`): draw the meter by hand.
- `crossterm-0.29.0/src/style.rs:163-179` -- `available_color_count()`: `COLORTERM`, else `TERM`; `24bit`/`truecolor` → 65535, `256` → 256, else 8.
- `ratatui-core` `TestBackend::new(w, h)`, `terminal.backend().buffer()`, `buf[(x, y)]`, `Cell::symbol()`, `.fg`, `.bg`, `.modifier`; `Frame::set_cursor_position`; `backend().cursor_position()`.
- `rust/units/core-i18n/src/port/catalog.rs:28-31,81` -- the language is one `AtomicBool` for the process: tests that draw serialize on one lock and set the language inside it.
- `rust/crates/airos-tui-io/src/recent.rs:91-100` -- the writing to copy for `settings.json` (`PrettyFormatter::with_indent(b" ")`, `private_file` 0600 from `data.rs:67`, `.new` then `rename`). `serde_json` has `preserve_order` (Cargo.toml:38): names kept in order.
- `rust/crates/airos-tui-io/src/panic.rs:19` -- the one hook (`grep set_hook`: only here). `rust/airos-tui/src/lib.rs:51-54` (`reported`) installs it; `ui/` adds none.
- `rust/airos-tui/tests/modules.rs` (1106 lines) -- its tokenizer, `Copy::with` planted copies, `client_in()`, `ORDERED`, `UI`: the source checks go here, beside `the_interface_uses_no_client`.
- `rust/airos-tui/tests/cli.rs:59-75,519-640` -- `child(name)` re-runs this test binary (`current_exe`, `--ignored --exact`) on an ignored `child_*` test, its environment given with `Command::env`: the pattern for a child process.
- `rustix` 1.1.6 (in the lock; `pty = ["fs"]`, `termios`): `openpt`, `grantpt`, `unlockpt`, `ptsname`, `tcgetattr`, `tcsetwinsize`. crossterm 0.29 takes stdin as its terminal when it is one (`terminal/sys/file_descriptor.rs:143-150`): the child gets the pty's slave as stdin and stdout, stderr a pipe; the test keeps the slave open to read its settings, and reads the master.
- `rust/airos-tui/tests/catalog.rs` -- every literal first argument of `tr(`/`n_(` under `rust/` must be a key of `airos-tui-catalog`'s `es.json`, and every key of the Python's must be there: a text only the Rust has goes only in that file.
- `airos_tui/screens/ui.py:108-129` -- `CONSOLE_GLYPHS`, `linux_console` (tmux `display-message -p '#{client_termname}'`, 3 s, any error → off).
- `/usr/share/consolefonts/Uni2-Terminus28x14.psf.gz` -- 791 characters (read with the psf2 reader `/tmp/opencode/e03s2/psf.py`, outside the repo; run it with `python3 -I`); `setupcon:558` takes `Uni2` for UTF-8. Lacks exactly DESIGN.md's `▓▀▄▌▐►◄✓○▁▂▃▅▆▇⚠`.
- `.github/workflows/tests.yml:118-192` -- the `rust` job runs `cargo test --workspace` with no tmux (only the e2e job installs it, `:98-99`; the runner's apt list has none).
- `docs/design.md:465` -- "Where the Rust program differs from the Python one".
- `rust/clippy.toml`, `Cargo.toml` lints -- `unsafe_code = "forbid"`; unwrap/expect/panic denied outside tests; functions ≤ 100 lines; files ≤ 600 (story 1).

## Tasks & Acceptance

**Execution:**
- [x] `rust/airos-tui/Cargo.toml`, `rust/Cargo.lock` -- ratatui as above, offline -- the stack (AD-15).
- [x] `rust/crates/airos-tui-io/src/settings.rs`, `src/lib.rs`, `tests/settings.rs` -- read the colors, write them keeping other names -- C20, E03-REQ-80 to 83.
- [x] `rust/airos-tui/src/ui/mod.rs`, `ui/terminal.rs`, `lib.rs` (`pub mod ui;`); `rustix` (`pty`, `termios`) as a dev-dependency -- the guard; a test whose child runs in a pseudo-terminal -- E03-REQ-68 to 71.
- [x] `ui/theme.rs`, `ui/glyphs.rs`, `ui/text.rs` -- tokens ×2 sets ×2 depths; symbols, border set, fallback and its detection; clean, cut, wrap -- E03-REQ-72 to 77.
- [x] `ui/` widget files (heading, list and rows, help line, field, password, form, value box, box, notice, confirmation, progress, page, scroll mark, tabs, meter, keys row) -- E03-REQ-78 to 78.22.
- [x] `ui/bar.rs`, `ui/panel.rs`, `ui/frame.rs` -- zones, small windows, Tab, `?`, `c` -- E03-REQ-78.23 to 78.34, 80.1.
- [x] `rust/airos-tui/tests/` -- `TestBackend` tests at every size, both languages, both sets and depths, every drawing checked against the font list; the frame against picture 2's columns -- E03-REQ-78, 79, risk check.
- [x] `rust/airos-tui/tests/console-font.txt` -- the 791 characters of `Uni2-Terminus28x14.psf.gz` (psf2 unicode table, first string of each glyph), with the file's name and sha256 -- E03-REQ-79.
- [x] `rust/airos-tui/tests/modules.rs` -- the source checks and their planted copies -- E03-REQ-68, 70, 71, 73, 74.1.
- [x] `rust/crates/airos-tui-catalog/locales/es.json` -- new texts, listed in Implementation Notes for the maintainer -- INV-9, E03-REQ-78.35.
- [x] `docs/design.md` -- the two differences -- E03-REQ-150.

**Acceptance Criteria:**
- E03-REQ-78.35: IF the maintainer has not approved each new text, THEN the build shall not be committed.
- Must not change: WHEN `compare_random.py` runs the binary of before against this one, it shall find no difference.

## Design Notes

- **A widget is a value and two functions:** `draw(&self, area, buf, &Look)` and, if it takes keys, `key(&mut self, KeyEvent) -> Answer` (the table "What each widget gives back"). `Look` is the colors (dark/light), the depth (256/16) and the fallback: given, never global, so a test draws any combination.
- **Files:** each ≤ 600 lines, one widget family per file; tests in several files under `rust/airos-tui/tests/`, with their shared helper as a `mod` of those tests (not `airos-tui-testing`: one crate uses it).
- **Detection takes values:** `console(term, tmux_set, ask)` with `ask` the tmux call (3 s limit, kill after); `depth(fallback, count)` with `count` from `available_color_count()` at the start. Tests give values; one child-process test checks the real `available_color_count()` path with its own environment.
- **Source checks** read tokens, as `modules.rs` does: a color is `Color` or a `Stylize` color method (`.red()`, `.on_blue()`…); a set is `symbols`, `border_set`, `BorderType`, `highlight_symbol`, `divider`.
- **The meter is drawn by hand** (`Gauge` has no setter for `█`).

## Verification

**How:** one `cargo` at a time, debug only; temporaries in `/tmp/opencode/e03s2/`. The implementer runs the first five; the orchestrator the rest, with the charger on, editing nothing meanwhile. Binary of before: `/tmp/opencode/e03s2/airos-tui-before`. The maintainer allowed the implementer's builds on battery this time; the e2e battery waits for the charger. No network: `cargo` with `--offline` when it would fetch.

**Commands** (in `rust/` unless said):
- `cargo fmt --all --check` -- clean.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean.
- `cargo test -p airos-tui --locked` and `cargo test -p airos-tui-io --test settings --locked` -- pass.
- `cargo tree -p airos-tui -i crossterm --locked` -- one crossterm, 0.29.0.
- `python3 tests/test_i18n.py` (root) -- pass.
- `cargo test --workspace --locked` -- pass.
- `cargo build -p airos-tui --locked`, then with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui` (root): `tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`; `tests/compare_programs.py`, `tests/compare_journals.py`; `tests/compare_random.py`, and with `--rust /tmp/opencode/e03s2/airos-tui-before --rust rust/target/debug/airos-tui` -- exit 0, no difference.
- `python3 -u tests/run.py --e2e` (root) -- 0 FAIL.

## Implementation Notes

**Built** (uncommitted; nothing calls `ui/` yet): `rust/airos-tui/src/ui/` -- `terminal` (the guard: raw mode and the alternate screen by hand, left in `Drop`), `theme` (`Look` = colors, depth, fallback; DESIGN.md's tokens in 256 as `Color::Indexed` and in 16; `Part` gives each component its style, always with a background), `glyphs` (every symbol, `BORDER`, `CONSOLE_GLYPHS`, `shown`, `console(term, tmux, ask)`, tmux asked for 3 s at most), `text` (`clean`, `lines`, `width`, `cut`, `wrap`, `put`, `paint`), `widget` (`Answer`, `Hint`, `Draw`), `heading`, `list` (rows, columns, help line, scroll), `help`, `scroll`, `meter`, `keys`, `field`, `buttons`, `form`, `boxes`, `valuebox` (`TextBox`, `ChoiceBox`), `notice` (`Confirmation`, `notice`), `progress`, `page`, `tabs`, `bar`, `panel`, `frame` (`Frame::key` routes Tab, `?`, `c`; `zones`; `draw`/`render`). `airos-tui-io::settings` (`Colors`, `colors`, `remember_colors`). Tests: `tests/{look,widgets,boxes,frame,terminal}.rs` with their helper `tests/screens/mod.rs` (every drawing checked against `console-font.txt` and the look's backgrounds), `airos-tui-io/tests/settings.rs`, and in `tests/modules.rs` `out_of_place` with `what_draws_the_screen_stays_in_its_place` (planted faults) and `nothing_that_draws_the_screen_is_out_of_its_place` (the real sources).

**New texts, approved by the maintainer as listed on 2026-12-21 (E03-REQ-78.35); "↓ {count} more lines" stays as the `ux-epic`'s table has it** -- only in `airos-tui-catalog`'s `es.json`. "Got it", "↓ {count} more lines" and "Help" are the `ux-epic`'s table's and need none. The Spanish marked (p) is the pictures' keys rows'.

| English | Spanish | Where |
|---|---|---|
| Enter | Intro (p) | The key's name in every keys row |
| choose · open · back | elegir (p) · abrir (p) · volver (p) | A list's keys; "choose" also buttons that are several verbs |
| section · disconnect | sección · desconectar | The panel's keys |
| scroll · read · page down | bajar (p) · leer (p) · bajar (p) | A page's keys; a long notice's |
| view | vista (p) | The tabs' keys |
| field · next · type to change it | campo (p) · siguiente (p) · escribe para cambiarlo (p) | A form's and a value box's keys |
| buttons · button · accept | botones (p) · botón (p) · aceptar (p) | The same, on the buttons |
| leave it as it was | dejarlo como estaba (p) | Esc in a form or a value box |
| close · cancel · stop | cerrar · cancelar (p) · detener | Esc in a notice, a confirmation, a progress |
| panel · colors · help | panel (p) · colores (p) · ayuda (p) | The frame's Tab, `c` and `?` |
| {seconds} s | {seconds} s | A progress's seconds |
| ← {view} ({n} of {count}) → | ← {view} ({n} de {count}) → | Tabs that do not fit (EXPERIENCE.md's own example) |
| This window is too small: make it at least {columns}×{rows}. | Esta ventana es demasiado pequeña: agrándala al menos a {columns}×{rows}. | Below 60×18 |

**Choices the plan left open, and deviations:**
- A notice's Esc gives "seen", as its button does (EXPERIENCE.md: a notice gives back "Seen"); a confirmation's is cancelled.
- A form's labels take the list's column, 22 to half the row; picture 5 draws 14.
- Every scroll says `↓ {count} more lines`; pictures 6 and 13 write "↓ sigue" and "↓ 4 más". "↑ {count} lines before" waits for Status (story 11), where the `ux-epic` puts it.
- In a window below 80×22 the content and the panel take the columns 0 to width-2, one empty column at the right as beside the panel; picture 13's heading reaches the last column. The panel alone keeps its empty rows between groups (picture 13's side list has none) and scrolls with its focus at 60×18.
- `c` and `? help` are in the keys row whenever the focus is not in a text field and the row fits; pictures 3, 6 and 7 leave one or both out. Where it does not fit, `c` leaves first, then Tab; `? help` stays, and the focus's keys are cut with `…` before it (the maintainer's rule, picture 13). The help page's row has its own keys and `c`.
- A box's keys are those of its last drawing (a long confirmation's "page down" turns into its buttons' once its end was drawn): the event loop draws before it asks again.
- A list in a box takes the box's empty columns: its focused row goes from border to border, its text 4 columns in.
- The bar writes two spaces between the device and the model (picture 2), ` · ` between the rest.
- `out_of_place` is not part of `wrong()`: in it, `the_interface_uses_no_client`'s 17 copies took 14 s more. That test takes about 26 s in debug now, as it reads every `ui/` file in each copy, and grows with `ui/`.

**After the review** (same checks, on the files touched): Tab in a small window shows the panel it goes to; below 60×18 the frame takes every key and changes nothing; an offset left by a narrower window is clamped (`Window::around`, `Page::key`, `Confirmation::key`); no subtraction overflows in a tiny box or page; `List::whole_size` sizes a `ChoiceBox`; a NUL leaves a field's start value; the scroll mark leaves the top once a line is above; the panel offers ↑↓ and Enter only when they act; Esc and ← end the scrolling of a page entered with Enter; a lone `\r` at a text's end shows as `?`; `remember_colors` removes `settings.json.new` when it fails; the tests' `spoken`, `said` and `columns` have one copy. A mutation of each fix made its new test fail.

**Verification run** (in `rust/`, debug, `--offline`): `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets --locked -- -D warnings` clean; `cargo test -p airos-tui --locked` all pass (look 10, widgets 12, boxes 14, frame 14, terminal 4 + 4 children, modules 13, catalog 8, cli 15); `cargo test -p airos-tui-io --test settings --locked` 5 pass; `cargo tree -p airos-tui -i crossterm --locked`: one crossterm, 0.29.0, through ratatui-crossterm 0.1.2 and ratatui 0.30.2; `python3 tests/test_i18n.py` no failures. A mutation (the guard without `disable_raw_mode`) made the three pseudo-terminal tests fail. The orchestrator's commands (workspace tests, the netns and compare scripts, the e2e battery) were not run here.

**The orchestrator's run, after the review's fixes** (debug, `--offline`, on battery with the maintainer's yes): fmt and clippy clean; `cargo test --workspace --locked` 294 passed, 0 failed (12 ignored: the children); one crossterm, 0.29.0; `test_i18n.py` no failures; with `AIROS_TUI_BIN` on the debug build, `test_neighbors_netns.py` and `test_networks_netns.py` no failures, `compare_programs.py` 66 cases and `compare_journals.py` 12, 0 differ; `compare_random.py` 270 seeds, 0 differ, and with `--rust` the binary of before against this one, 270 seeds, 0 differ; `tests/run.py --e2e` 2795 OK, 0 FAIL, 0 skipped (463 s).

Pushed to `rust-port` on 2026-12-21, with the maintainer's yes: `b833ae2`. CI's run 50746528962 is green in its five jobs, with Python 3.10 among them, and the release's run 50746528889 builds and proves both targets, with no draft.

## Plan Change Log

## Review Triage Log

Loop 1 (four lenses; the same finding from several is one row):

| # | Lens | Location | Finding | Verdict | Evidence | Route |
|---|---|---|---|---|---|---|
| 1 | VG, ADV1, EC, Q | `ui/frame.rs:198-204` `tab` | Tab in a small window focuses a hidden panel; at 98×30 again the focus is in an invisible panel | medium | Read: the small branch sets `focus = Panel` and leaves `panel_hidden`; `zones` then draws no panel while `key` routes to it | patch |
| 2 | ADV2, EC, Q | `ui/frame.rs:158-185` `key` | Keys act on what is not drawn while the window is below 60×18 | medium | `key` never reads `size`; EXPERIENCE.md: "Nothing is lost while it waits"; Enter on an unseen confirmation presses it | patch |
| 3 | ADV3, EC | `ui/page.rs:57-81`, `ui/notice.rs:88-101`, `ui/scroll.rs:22` | A stale `offset` after the window grows: the help's first lines hidden, ↑ does nothing for several presses | medium | `around(offset, offset, …)` moves the window to the stale focus past `total`; `key` starts from `self.offset` | patch |
| 4 | ADV4, EC×3, Q | `ui/notice.rs:173,179`, `ui/page.rs:110,121`, `ui/progress.rs:78` | Subtractions overflow in small areas: a panic in debug | low | Read: `inside.height - 2 - 1` and `width - 4` with no floor; unreachable through the frame, reachable through the public `draw`; fix is saturating arithmetic | patch |
| 5 | VG3, ADV8, Q | `ui/list.rs:196` | A literal `·` outside `ui/glyphs.rs` | low | Read; the plan's Never names any symbol outside `glyphs.rs`; `glyphs::DOT` exists | patch |
| 6 | VG1 | `tests/frame.rs` | No test presses `c` with the help open | gap | Pre-verified by the lens | patch |
| 7 | ADV12, Q | `ui/page.rs:60` | Esc leaves a page entered with Enter still scrolling | medium | Read: `Cancelled` without `scrolling = false`; EXPERIENCE.md: "Enter goes into it, to scroll" | patch |
| 8 | ADV10, EC | `ui/valuebox.rs:192-206` | `ChoiceBox::size` ignores the list's label column and heading row: values cut, a scroll mark with room to spare | low | Read: width from `whole(i)`, height from `rows().len()` | patch |
| 9 | ADV11, EC, Q | `ui/field.rs:131-160` | A NUL in a start value moves the drawn cursor off the editing point | low | Read: `shown()` cleans, `cursor` counts raw chars | patch |
| 10 | ADV13 | `ui/scroll.rs:61` | The scroll mark stays at the top with a small offset | low | Read: `rows * offset / total` floors to 0 | patch |
| 11 | ADV14, Q | `ui/panel.rs:89-95` | The panel's hints always offer ↑↓ and Enter | low | Read; E03-REQ-78.22; `List::hints` filters | patch |
| 12 | ADV16, EC | `ui/terminal.rs:1-3` | The doc says the guard leaves the screen "at any end"; `process::exit` and signals skip `Drop` | low | Read; a doc correction | patch |
| 13 | Q | `ui/frame.rs:291-298`, `ui/keys.rs` | The keys row does not fit at 60 columns: `? help` is cut or lost | medium | Counted: 72 columns in English for 58; picture 13 drops `Tab` and `c`. The maintainer decided the rule (Always) | patch |
| 14 | EC | `ui/text.rs:36` | A lone `\r` at a text's end vanishes instead of showing as `?` | low | Read: `strip_suffix('\r')` on the last piece too | patch |
| 15 | Q | `airos-tui-io/src/settings.rs:77-79` | `settings.json.new` stays when the write or the rename fails | low | Read: no cleanup on error | patch |
| 16 | Q | `tests/{boxes,frame,widgets}.rs` | Helpers `spoken`, `said`, `columns` copied beside `tests/screens/mod.rs` | low | Grep; RULES.md: each helper has one copy | patch |
| 17 | Q | `tests/frame.rs:52` | The bar is tested in one language and only in one-row buffers | low | Read; E03-REQ-78 asks both languages | patch |
| 18 | Q | `tests/frame.rs:259` | The risk check's comment claims the help line, no assertion checks it | low | Read; DESIGN.md puts the help in the content's last rows | patch |
| 19 | ADV5, ADV6, ADV7, EC, Q1 | `tests/modules.rs:59-85,589-634` | The source checks are token lists narrower than E03-REQ-71, 73, 74.1 (palette or tuple colors, `io::stdout`/`stderr` writes, ratatui widgets with their default sets; `glyphs::BORDER` could not be used outside `glyphs.rs`) | low | Read; no ratatui widget, write or such color exists in `ui/` today (all drawn by `put`), and every drawing passes the font test; the plan's Design Notes defined the lists. Rejected: unlikely now, fix is a redesign; noted for stories 13 and 14 | reject |
| 20 | ADV15 | `es.json`, `ui/scroll.rs:51` | "↓ 1 more lines"; "bajar" for both scroll and page down | — | Text matters: put to the maintainer with the new texts (E03-REQ-78.35) | approval |
| 21 | ADV17 | `ui/text.rs:96` | `wrap` has no hanging indent for bullets, as the Python's `wrap_lines` | low | Read; no help text exists yet (each comes with its section, 11 to 15) | defer |
| 22 | EC | `ui/meter.rs:31-42` | The meter rounds unlike the Python's `_bar` (`device/tools.py:87`) in 6 pairs | low | `_bar` is Alignment's (story 14); no requirement ties them | defer |
| 23 | Q | `rust/RULES.md:20` | The Data folder rule does not list `settings.json` | low | Read; a rules file | defer |
| 24 | Q | `ui/notice.rs:97` | A notice's Esc gives Seen, not cancelled as the matrix | false | E03-REQ-78.2 binds a notice to EXPERIENCE.md's table, where it gives back Seen alone | reject |
| 25 | EC | `ui/theme.rs:45-47` | Any other `COLORTERM` gives 16 colors on a 256-color `TERM` | false | E03-REQ-76: fewer than 256 from `available_color_count()` is 16 | reject |
| 26 | EC | `ui/list.rs:289`, `panel.rs:114`, `form.rs:226` | A list's offset from 60×18 stays at 98×30, against E03-REQ-78.34 | false | E03-REQ-78.34 is about a window below 60×18, where nothing but the sentence is drawn | reject |
| 27 | EC | `ui/form.rs:140-147` | An error of `check_all` past the last field is dropped | low | A caller's bug; unlikely; fix adds a branch | reject |
| 28 | EC | `ui/text.rs:105-114` | Leading spaces go when the first word does not fit | low | Unlikely; fix adds branches | reject |
| 29 | EC | `ui/buttons.rs:82-99` | Buttons wider than the area hide the focused one | low | Two or three short buttons in ≥ 50 columns; fix adds layout | reject |
| 30 | EC | `ui/valuebox.rs:122-147`, `ui/bar.rs:186` | A text box in under 7 rows, a bar of height 0, draw past their area | low | Unreachable from the frame (≥ 14 content rows, bar row 1); fix adds guards | reject |
| 31 | EC | `airos-tui-io/src/settings.rs:77` | Two runs pressing `c` together share `settings.json.new` | low | As `recent.json`; unlikely | reject |
| 32 | EC | `airos-tui-io/tests/settings.rs:108` | The unwritable-folder test fails as root | low | No suite runs as root (CI's runner user) | reject |
| 33 | EC | `airos-tui-io/src/settings.rs:59-79` | `1e400` or NaN rewrite a hand-edited file | low | Hand-edited numbers; unlikely | reject |
| 34 | ADV9 | `airos-tui-io/src/settings.rs:72` | A file that cannot be read is written over, losing its names | low | Only with a file unreadable but a folder writable; E03-REQ-81 reads it as dark; unlikely | reject |
| 35 | Q | `ui/terminal.rs:35-37` | ratatui's `Terminal` drop may `eprintln!` if the cursor cannot be shown | low | Only on a dead terminal, where nothing reaches the user; fix adds complexity | reject |
| 36 | Q | E03-REQ-78.35 | The new texts are not approved yet | false | Not a code defect: step 5 asks it before the commit | reject |
