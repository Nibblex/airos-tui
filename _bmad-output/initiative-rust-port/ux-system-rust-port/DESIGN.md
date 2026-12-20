---
name: airos-tui
description: The look of airos-tui's screens in Rust, a terminal program read at a desk and at the tower.
status: final
updated: "2026-12-20"
sources: [ux-system-rust-port.md, ../arch-spine-rust-port/arch-spine-rust-port.md, ../../../docs/design.md]
colors:
  surface: '#000000'
  ink: '#D0D0D0'
  muted: '#808080'
  line: '#585858'
  accent: '#5FD7FF'
  on-accent: '#000000'
  ok: '#87D787'
  warn: '#FFD75F'
  bad: '#FF5F5F'
  bar: '#303030'
  bar-ink: '#D0D0D0'
  resting: '#444444'
  resting-ink: '#D0D0D0'
  alert: '#FFD75F'
  on-alert: '#000000'
  surface-light: '#FFFFFF'
  ink-light: '#000000'
  muted-light: '#585858'
  line-light: '#808080'
  accent-light: '#005FAF'
  on-accent-light: '#FFFFFF'
  ok-light: '#005F00'
  warn-light: '#875F00'
  bad-light: '#AF0000'
  bar-light: '#000000'
  bar-ink-light: '#FFFFFF'
  resting-light: '#D0D0D0'
  resting-ink-light: '#000000'
  alert-light: '#FFD700'
  on-alert-light: '#000000'
typography:
  body: { note: 'The terminal sets the font and its size. The program has one size.' }
  strong: { fontWeight: bold }
  figure: { note: '3×5 pixels per digit; each pixel is 4 columns × 2 rows of █' }
spacing:
  gap: 1ch
  panel: 18ch
  divider: 1ch
  label: 22ch
  help: 2 rows
components:
  bar: { backgroundColor: '{colors.bar}', textColor: '{colors.bar-ink}', height: 1 row }
  bar-alert: { backgroundColor: '{colors.alert}', textColor: '{colors.on-alert}', typography: '{typography.strong}' }
  panel: { backgroundColor: '{colors.surface}', textColor: '{colors.ink}', width: '{spacing.panel}' }
  heading: { textColor: '{colors.accent}', borderColor: '{colors.line}' }
  row: { backgroundColor: '{colors.surface}', textColor: '{colors.ink}' }
  row-focused: { backgroundColor: '{colors.accent}', textColor: '{colors.on-accent}', typography: '{typography.strong}' }
  row-resting: { backgroundColor: '{colors.resting}', textColor: '{colors.resting-ink}' }
  row-changed: { textColor: '{colors.warn}', typography: '{typography.strong}' }
  field: { backgroundColor: '{colors.resting}', textColor: '{colors.resting-ink}' }
  button: { backgroundColor: '{colors.resting}', textColor: '{colors.resting-ink}' }
  button-focused: { backgroundColor: '{colors.accent}', textColor: '{colors.on-accent}', typography: '{typography.strong}' }
  box: { borderColor: '{colors.accent}', backgroundColor: '{colors.surface}' }
  box-warning: { borderColor: '{colors.warn}' }
  box-error: { borderColor: '{colors.bad}' }
  meter: { textColor: '{colors.ok}', trackColor: '{colors.line}' }
  stale: { textColor: '{colors.muted}' }
  help: { textColor: '{colors.ink}', borderColor: '{colors.line}' }
---

# airos-tui: how it looks

[EXPERIENCE.md](EXPERIENCE.md) says how it behaves. The pictures are in [mockups/screens.txt](mockups/screens.txt), and with their colors in [mockups/screens.ans](mockups/screens.ans) (`less -RS`). These two documents win over any picture.

## Brand & Style

A measuring instrument: quiet until something needs the reader. One accent says where you are, and yellow says what you changed. Nothing decorates, and nothing moves except live data.

## Colors

Two sets, chosen by the maintainer: a sober dark one, and a light one for the sun. Each token `x` of the dark set has its `x-light`; components name the dark token, and the light set swaps it. The program paints `{colors.surface}` itself, so the contrast does not depend on the terminal's own background.

| Role | Says | Dark | Light | Contrast, dark / light |
|---|---|---|---|---|
| `{colors.ink}` | Values and texts | 252 | 16 | 13.6 / 21.0 |
| `{colors.muted}` | Labels, notes, old data | 244 | 240 | 5.3 / 7.1 |
| `{colors.line}` | Rules, borders, empty part of a meter | 240 | 244 | 3.0 / 3.9 |
| `{colors.accent}` | Where the focus is; headings | 81 | 25 | 12.7 / 6.4 |
| `{colors.ok}` | Good | 114 | 22 | 12.1 / 8.0 |
| `{colors.warn}` | Changed here, or needs care | 221 | 94 | 15.1 / 5.7 |
| `{colors.bad}` | Failed, or wrong | 203 | 124 | 7.1 / 7.4 |
| `{colors.bar-ink}` on `{colors.bar}` | First and last row | 252 on 236 | 231 on 16 | 8.6 / 21.0 |
| `{colors.resting-ink}` on `{colors.resting}` | Fields, buttons, the open section | 252 on 238 | 16 on 252 | 6.3 / 13.6 |
| `{colors.on-alert}` on `{colors.alert}` | Pending changes, test mode | 16 on 221 | 16 on 220 | 15.1 / 15.0 |

The numbers are xterm's 256-color palette. `{colors.line}` never carries text.

**Sixteen colors.** A terminal that says it has 16 colors or fewer, such as Linux's text console, gets these names instead [ASSUMPTION: not seen on a real text console yet; E03 checks it there]:

| Role | Dark | Light |
|---|---|---|
| surface / ink | black / white | white / black |
| muted, line | bright black | bright black |
| accent, focus | cyan; black on cyan | blue; white on blue |
| ok / warn / bad | green / yellow / red, bold | green / magenta / red |
| bar, resting | black on white | white on black |
| alert | black on yellow | black on yellow |

## Typography

The terminal owns the font. The program has bold (`{typography.strong}`), for what has the focus and for changed or live values, and big figures (`{typography.figure}`), only in the alignment. No italics, underline or blinking: the text console does not draw them alike.

**Glyphs.** The text console's font (Terminus 28×14 of `console-setup`, 791 characters) was read on 2026-12-20.

| Use | Glyph | On the text console |
|---|---|---|
| Rules and boxes | `─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼` | The same |
| Meters, figures, airView | `█ ░ ▒ · •` | The same; airView's fourth shade is `▓` |
| Arrows, separators, cut | `← → ↑ ↓ · …` | The same |
| Warning | `!` | The same; `⚠` in a catalog text is drawn `!` |
| Sparkline | `▁ ▂ ▃ ▄ ▅ ▆ ▇ █` | `_ _ ░ ░ ▒ ▒ █ █` |
| Darkest shade but one | `▓` | `#` |

The font also lacks `▀ ▌ ▐ ► ◄ ✓ ○`. Do not use them; they have no fallback.

## Layout & Spacing

The unit is the terminal's cell.

| Zone | Rows or columns |
|---|---|
| Bar | Row 1: device, model, firmware and address at the left; the signal, while something reads it, and the changes at the right |
| Panel | `{spacing.panel}` columns from the left, its divider, and one empty column |
| Content | The rest but one column at the right: 77 columns in a window of 98, 59 in one of 80 |
| Help | The last `{spacing.help}` of the content, under a rule; more when the text needs them |
| Keys | Last row |

The values of a list start in the same column. The labels take what the longest one needs, from `{spacing.label}` to half of the row.

## Elevation & Depth

One level: a box with its border in `{colors.accent}` over the content, which stays in sight around it. No shadows.

## Shapes

Square corners, from the glyphs `┌ ┐ └ ┘`. Only what stands over the content, or asks for a decision, has a box. Groups of data have a heading with a rule instead.

## Components

| Component | Anatomy | States |
|---|---|---|
| Bar | `{components.bar}`, one row | `{components.bar-alert}` on its right end with changes pending or in test mode |
| Panel | `{components.panel}`: one section per row, `*` in its last column if it has changes | Focused `{components.row-focused}`; open, with the focus in the content, `{components.row-resting}`, its `*` in the same color |
| Heading | `{components.heading}`: `─ Title ───` to the content's width | — |
| Row of a list | `{components.row}`: mark, label, value | `{components.row-focused}`; changed: `*` and `before: …` in `{components.row-changed}`, and in the row's own text color with the focus |
| Field | `{components.field}`: label outside, value inside | Focused `{components.row-focused}`; wrong: `!` and the reason, beside it or under it, in `{colors.bad}` |
| Button | `{components.button}`: two spaces on each side of its text | `{components.button-focused}` |
| Box | `{components.box}`: title in its top border, one empty column inside | `{components.box-warning}`, `{components.box-error}` |
| Scroll mark | `█` and `░` in the box's right column, and `↓` with what is left | Hidden when everything fits |
| Meter | `{components.meter}`: `█` for the value, `░` for the rest | Takes the color of its value |
| Old data | `{components.stale}`, with its age in the heading | — |
| Help | `{components.help}`: the focused row's text, whole | — |

## Do's and Don'ts

- Do pair every color with a sign or a word: `*`, `!`, `before:`, a name.
- Do keep yellow for what the user changed or must watch.
- Do draw with the glyphs of the table above, and no others.
- Don't put a box inside a box, or a border around a plain list.
- Don't use `{colors.muted}` or `{colors.bad}` on `{colors.bar}`, or `{colors.warn}` on `{colors.accent}` or `{colors.resting}`.
- Don't cut a text without `…`.
