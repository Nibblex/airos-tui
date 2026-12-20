---
title: "airos-tui in Rust: the screens"
template: ux-system
version: 1.1.0
status: final
created: "2026-12-20"
updated: "2026-12-20"
companions: [DESIGN.md, EXPERIENCE.md]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md, _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, docs/design.md, airos_tui/screens/ui.py]
---

# airos-tui in Rust: the screens

## Table of Contents

- [Design brief and foundation](#design-brief-and-foundation)
- [Visual identity and tokens](#visual-identity-and-tokens)
- [Information architecture](#information-architecture)
- [Component and state patterns](#component-and-state-patterns)
- [Interaction and accessibility](#interaction-and-accessibility)
- [Key system flows](#key-system-flows)
- [Artifacts and handoffs](#artifacts-and-handoffs)
- [Open questions](#open-questions)

## Design brief and foundation

This settles OQ-3, how the new screens look and fit a small terminal, for E03 to E08. Each epic's own screens wait for its `ux-epic`.

- [DESIGN.md](DESIGN.md): the look. Colors, glyphs, measures and the parts of each component.
- [EXPERIENCE.md](EXPERIENCE.md): the behavior. Sections, components, states, keys and flows.
- **Who and where:** the maintainer, at a desk and at the tower, on a uConsole. kmscon at 98×30 (98×29 inside tmux), DejaVu Sans Mono, 256 colors, measured on 2026-12-20. Linux's text console would give about 91×25 [ASSUMPTION: worked out from Terminus 14×28 on 1280×720, not measured].
- **Settled before this, elsewhere:** ratatui on crossterm (AD-15), flows that ask through a `Prompt` (AD-11), English and Spanish (INV-9). No earlier brand or design system.

## Visual identity and tokens

Two sets of colors, chosen by the maintainer: a sober dark one with one accent, and a light one for the sun. One key changes between them, and the program remembers the last one used. A third one, of high contrast, was offered and not chosen. See [Colors](DESIGN.md#colors) and [Typography](DESIGN.md#typography).

## Information architecture

A panel of sections at the left, the open one at the right. The maintainer chose it over one thing at a time, as today, and over a dashboard. It hides by itself where the width is needed, and Tab hides it or shows it anywhere. See [Information Architecture](EXPERIENCE.md#information-architecture).

## Component and state patterns

What bothers the maintainer most today is not seeing what they changed. So the changes are in sight at four places: the bar, the panel, the row and the section "Changes".

Also chosen by the maintainer: forms with every field at once and the error beside its field; rows cut with `…` and read whole below; long notices that scroll and are never cut. See [Component Patterns](EXPERIENCE.md#component-patterns) and [State Patterns](EXPERIENCE.md#state-patterns).

## Interaction and accessibility

Arrows and Enter do everything, as the maintainer asked. The only shortcuts are Tab, `c` and `?`, and nothing needs them. No formal accessibility standard was asked for; the floor is legibility. See [Interaction Primitives](EXPERIENCE.md#interaction-primitives) and [Accessibility Floor](EXPERIENCE.md#accessibility-floor).

## Key system flows

UJ-1, UJ-2, UJ-3 and UJ-5 of the PRD go through these screens; UJ-4 has none of its own. See [Key Flows](EXPERIENCE.md#key-flows).

## Artifacts and handoffs

[mockups/screens.txt](mockups/screens.txt) has thirteen pictures, with data of the simulator and some filler; [mockups/screens.ans](mockups/screens.ans) has the same with colors. DESIGN.md and EXPERIENCE.md win over them.

| Picture | Shows |
|---|---|
| 1 | Connect |
| 2 | Status, with the panel |
| 3, 4 | A section with a change; one value, and going back |
| 5, 6 | A form with an error; a long confirmation, in the first setup |
| 7, 8 | Changes; test mode |
| 9 | The antenna does not answer |
| 10, 11 | Alignment, dark and light |
| 12 | airView |
| 13 | 60×18 |

**For E03's architecture (Winston):**

- Status and the test box read the status every second while open (the maintainer, 2026-12-20). The Python version reads it once, so the comparison of journals needs to know it.
- A form asks for several values at once, so `Prompt` needs that call besides one text and one choice.
- The panel, the bar and the count of a test go on living while a flow waits for an answer.
- The glyph fallback table of AD-15 is in [Typography](DESIGN.md#typography); the one of 16 colors, in [Colors](DESIGN.md#colors).
- The colors are remembered (the maintainer, 2026-12-20): a new file in the data folder, which the Python version does not have. Its name and format are the architecture's.
- The checks of an address, a netmask and a number live today in `airos_tui/screens/app.py` (`_ask_ip`, `_ask_mask`, `_ask_int`), not in a unit. A form needs them as functions without a screen, with the same words.
- The limits of several fields together are `new_problems` of `device-limits`; its warnings can be accepted, its errors cannot.
- [What each widget gives back](EXPERIENCE.md#what-each-widget-gives-back) is the floor of `Prompt`.
- "Changes" needs a name for each setting's keys. E04 defines that map, and each settings epic fills its part.

## Open questions

| Question | Owner | When |
|---|---|---|
| Do the 16 colors read well on a real text console? | The maintainer, with E03's first binary | E03 |

Answered: the alignment's figure turns yellow from 3 dB below the best ([E03's screens](../tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md#alignment), the maintainer, 2026-12-20). An airOS 6 that answers only over HTTPS is an antenna like any other, with no state of its own (E03's AD-59, OQ-6).
