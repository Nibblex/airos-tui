---
name: airos-tui
status: final
updated: "2027-01-01"
sources: [ux-system-rust-port.md, ../prd-rust-port/prd-rust-port.md, ../arch-spine-rust-port/arch-spine-rust-port.md, ../../../docs/design.md]
---

# airos-tui: how it behaves

[DESIGN.md](DESIGN.md) says how it looks. The pictures are in [mockups/screens.txt](mockups/screens.txt); "picture 3" is the third one there. This document wins over any picture. Texts are given in English; the pictures show the Spanish ones. [E03's screens](../tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md) win over pictures 1, 10, 11 and 12 where they differ: today's rows of "Other ways", the alignment's meter with no dBm scale and no capacity, and today's names of airView's views.

## Foundation

A terminal program for one person with one antenna, used at a desk and at the tower on a uConsole. Keyboard only. It works from 60×18. Its usual window is 98×30, or 98×29 inside tmux.

Three rules come before the others:

1. **Arrows and Enter do everything.** No function needs another key, except writing a text, and Esc to go back.
2. **What you changed is always in sight.** The bar counts it, the panel marks its section, and its row says what was there before.
3. **Nothing is lost in silence.** A text that is cut can be read whole. Data that is old says so. A change not sent stays until the user drops it.

## Information Architecture

Before connecting there is one list (picture 1). After connecting there is a panel of sections at the left and the open section at the right (picture 2).

| Section | Holds (the screens of 2.1.3) | Epic |
|---|---|---|
| Connect, without the panel | Recent devices, an address to write, searching, the active search with its ports, a found device's data before connecting, the user and the password, forgetting the recent ones | E03 |
| Status | Device and link status | E03 |
| Stations | Stations and a station's data | E03 |
| Stations: its actions | Kick one or all; on a station, reconnect | E04 |
| Graphs | Capacity, throughput and latency | E03 |
| Alignment | Align the antenna | E03 |
| airView | Waveform, waterfall, ambient noise by minute and by hour | E03 |
| Quick settings | Name, SSID, WPA2 key, power | E04 |
| Wireless | Wireless, its security, MAC access control, backup SSID, advanced | E05 |
| Network | Network, VLAN, DHCP, PPPoE, port forwarding, firewall, advanced | E06 |
| Services | Services, UISP, watchdog | E07 |
| System | Firmware, device, date, accounts, location, management radio, maintenance, backups | E07, E08 |
| Tools | Site survey (its list), the antenna's Device Discovery, ping, traceroute, speed test, search from this computer | E03 |
| All keys | Search and edit any configuration key | E04 |
| Changes | View, test, apply, drop; read the configuration again; keep or go back in test mode | E04 |
| Program | Colors, the panel shown or hidden, help, version | E03 |

- The panel shows only the sections that this antenna has and that this version of the program has. A missing section leaves no gap. On airOS 6, the help says which ones are in the antenna's web.
- A section with more than one level opens the next one in the same place. Its heading says the way: `Network · Management IP`.
- One box at a time stands over the content. A box never opens another box: it closes first.
- First setup (E08) takes the whole window, without the panel: the antenna has no sections yet.

### What each section reads, and when

Moving through the panel asks the antenna for nothing. A section reads when it is entered, as today's program does when it opens that screen (INV-1).

| Section | Beside the panel, before entering | Reads | When |
|---|---|---|---|
| Status | The last status read, with its age | The status | On entering, and every second while open (new; today once) |
| Stations | Its last list, with its age, or a sentence | The status twice, a second apart | On entering, and on "Read them again" |
| Graphs, Alignment | A sentence that says what it is | The status | On entering, and every second while open |
| airView | A sentence that says what it is | The status and the spectrum | The status on entering and every second; the spectrum every 800 ms, or 400 ms when nothing was new; while open |
| Tools | Its list of tools | What each tool asks for | When that tool starts |
| Quick settings, Wireless, Network, Services, System, All keys | Their rows, from the configuration already read | What today's screen reads, if anything | On entering that screen |
| Changes | Its rows | Nothing; in a test, the status | In a test, every second while open (new; today once) |

- On connecting, the program reads what today's does, in its order. Then it enters Status.
- "Open" means that the focus is in the section, or that it fills the window. Going back to the panel stops its readings.

## Voice and Tone

| Do | Don't |
|---|---|
| "No answer for 12 s. It goes on trying." | "Connection error (timeout)" |
| `"192.168.1.300" is not a valid IPv4 address (for example 192.168.1.20).` | "Invalid IP" |
| "If you do not confirm, the antenna goes back by itself" | "Rollback enabled" |
| Name a setting as the antenna's web does | A new name for a known field |
| Buttons with a verb: "Keep", "Go back to what was there" | "Yes", "OK", "No" |

Spanish speaks to the reader as "tú". A message says what happened, then what the user can do. Every text goes through the catalog, in both languages (INV-9).

## Component Patterns

Their looks are in [DESIGN.md](DESIGN.md#components). The last column is what a flow asks for through its `Prompt` (AD-11).

| Component | Behavior | `Prompt` asks |
|---|---|---|
| **Bar** | Always there: device, model, firmware, address, signal, and the state of the changes. The signal shows only while the open section reads the status. In a narrow window it drops the model, the firmware and the signal, in that order; never the changes. | — |
| **Panel** | ↑↓ moves between sections, and the content shows [what is already read](#what-each-section-reads-and-when). → or Enter enters the section. `*` marks a section with changes. | — |
| **List** | One row per option. ↑↓ moves, Enter opens. It remembers the row when the user comes back. | Choose one |
| **Filtered list** | For a list of keys or countries. The focus stays in the rows, and what is written filters them, shown above. Nothing needs it, as ↑↓ still reaches every row. | Choose one |
| **Settings row** | Label and value. Changed: `*`, the new value and `before: …`. Enter opens its value, its list or its form. A setting that two sections show, such as the SSID, is marked in both. | — |
| **Value box** | A list or a field over the content (picture 4). On a changed setting it also offers "Go back to {the value before}". | Choose one, or a text |
| **Form** | Every field of a thing at once (picture 5). See [its rules](#forms). | Several texts and choices |
| **Password field** | For the passwords of a user: a field that shows `•` for each character, and no value before. A WPA key is not one: it is shown as today. | A password |
| **Confirmation** | The question, what will happen, its warnings, and two or three buttons with verbs. The focus starts on the same button as in today's program. | A decision, with a time limit if it has one |
| **Notice** | A text with one button: "Got it". | Show a text |
| **Progress** | What it does now, how much is done if known, and the seconds. Esc stops it when it can be stopped. | Progress |
| **Live screen** | Redraws in place at its web's rate. It starts with the panel hidden when it needs the width. | — |
| **Tabs** | Views of one live screen in a row (picture 12). ←→ changes the view. | — |
| **Help line** | The focused row's explanation, and the whole text of a cut row. | — |

### Forms

- A field is checked while it is written. Its error goes beside it, or under it when it does not fit, in the words of today's program.
- "Accept" waits until no field has an error. A check of several fields together runs on "Accept", and its error goes to the first field it names.
- A warning is not an error: on "Accept", a confirmation shows it and asks whether to use the value anyway.
- A field that does not apply to what another one says, such as the gateway with DHCP, is not shown. Its value is kept in case the other one goes back.
- A form taller than its place scrolls with the focus.

### What each widget gives back

| Widget | Gives back |
|---|---|
| List, filtered list | The row chosen, or cancelled |
| Value box, password field | The text, or cancelled. An empty text is a text. |
| Form | Every value, or cancelled. Never some of them. |
| Confirmation | The button pressed, cancelled, or the time ran out. Today's program gives the last two the same answer; here a test needs them apart, as Esc leaves it going on. |
| Notice | Seen |
| Progress | Finished, or stopped |

Cancelled leaves everything as it was. An antenna that does not answer, or a session that ends, is an error of the flow, not an answer of a widget. One flow asks at a time.

### Changes

- A change is a setting by its name: section, label, the value before and the new one.
- A key that no section names, such as one edited in "All keys", is a change with its key as its name.
- The bar counts the rows of "Changes". A setting that writes several keys is one change.
- Enter on a change opens a box with its keys, the values before and the new ones, and two buttons: "Go to it" and "Undo it".

### Texts that do not fit

- In a list, a row takes one line. First `before: …` goes, then the value is cut with `…`. A label longer than its column is cut too. The help line shows the three whole while the row has the focus.
- The help line grows to the lines it needs, taking them from the list. The focused row stays in sight.
- A notice or a confirmation taller than the window scrolls. Enter goes down a page until the end was seen, and only then presses (picture 6).
- A paragraph wraps between words to its width. A word wider than that is split.
- `↓ more` says that something is left.
- A page of data taller than its place shows its first lines and how many are left. Enter goes into it, to scroll.

## State Patterns

| State | What the user sees |
|---|---|
| **First reading** | The panel and the headings at once, with `…` in place of each value. No empty window. |
| **Reading again** | The last data stays. Nothing blinks. |
| **Empty** | One sentence with the reason and the next step: "No stations connected." |
| **No answer, in a live section** | From 3 s after the last answer, or as soon as a read fails, a line in `{colors.bad}` with the seconds since it, or with the text of an answer that is an error. It goes on trying at its own rate. The last data stays, in `{colors.muted}`; nothing takes the focus (picture 9). |
| **No answer, to something the user asked for** | A notice with the error, as today. What was written and the changes stay. |
| **Session ended** | Nothing: the program logs in again by itself, once. If the antenna refuses, it asks for the password over the same section. |
| **Wrong value** | The reason beside the field. The value stays as it was written. |
| **The antenna refuses** | A notice with what the antenna says, and the changes still pending. A read-only account gets this one too. |
| **Pending changes** | The bar: "2 changes not applied". The panel: `*` and "Changes (2)". |
| **Test mode** | The bar counts the time down in every section, also in a whole-window one. "Changes" becomes "Test 2:41" and opens by itself when the test starts (picture 8). |
| **Configuration changed elsewhere** | Before writing, a confirmation names the keys that changed. If accepted, the pending changes are prepared again on top. |
| **A test already going on in the antenna** | The bar shows it. What would be sent waits until that test is kept or reverted, and the program says so. |
| **Not in this antenna** | The section or the row is not shown. |
| **Turned off in the antenna** | Shown, with the antenna's reason. |
| **No encryption** | When HTTPS does not answer and HTTP does, a confirmation says what it means before any password is sent. With `http://` or `--http`, it does not ask. |
| **Just connected** | What the antenna has to say, one after another and in today's order: repeated keys, notes, a test going on, a backup waiting, an emergency, a firmware waiting, the daily check for a new one. Then Status. See [its buttons](#just-connected). |
| **No link, or several** | Without a link, Status and Alignment say so. With several stations, Alignment and Graphs first ask which one; Status and the bar say how many there are, in place of a signal. |
| **airOS 6** | Alignment has the local side only, as airOS 6 gives no other. |
| **Window too small** | Below 60×18, one sentence asks for a bigger one. Nothing is lost while it waits. |
| **The program failed** | The screen comes back with a notice: what it was doing, and where `last-error.txt` is. Changes stay (AD-18). |

Leaving with changes pending, or during a test, always asks first.

### Just connected

Some of these notices have buttons that write in the antenna. An epic that only reads shows what is waiting, with "Got it" alone, and each button comes with its owner.

| What is waiting | Its buttons | Epic |
|---|---|---|
| A test going on | "Keep", "Go back to what was there" | E04 |
| A backup uploaded and not applied | "Apply", "Discard" | E08 |
| An emergency: the antenna restarted by itself | "Download the support info", "Dismiss", "Later" | E08 |
| A firmware uploaded, or a new one in the daily check | "Update", "Discard" | E08, which also brings the daily check |

## Interaction Primitives

Esc always goes back. ← goes back too, only where nothing is side by side. In the list before connecting, Esc leaves the program and ← does nothing.

| Focus on | ↑ ↓ | ← | → | Enter | Esc |
|---|---|---|---|---|---|
| The panel | Section | — | Into the content | Into the content | Asks whether to disconnect; then the list before connecting |
| A row | Row | Back one level; from the first, to the panel | — | Opens it | As ← |
| A filtered list | Row | Back | — | Opens it | Clears what was written; then, back |
| A text field | Field, and after the last the buttons | Letter | Letter | Next field; from the last, goes to "Accept". In a box with one field, accepts | Leaves the form as it was |
| A field with a list | As above | — | — | Opens its list | Leaves the form as it was |
| Buttons | ↑ to what is above | Button | Button | Presses it | Back |
| Tabs of a live screen | Scrolls, if it does not fit | View | View | — | Back |
| A page of data, or a live screen without tabs | Scrolls, if it does not fit | Back | — | — | Back |
| A long text with buttons | Line | Button | Button | A page down; at its end, presses | Back |

| Key | Does |
|---|---|
| Tab | Hides the panel or shows it. The focus stays where it was; if it was in the panel, it goes to the content. In a small window it shows the panel alone, with the focus in it, and again goes back. With a box open, nothing. |
| c | Changes between the dark and the light colors |
| ? | Help of this screen. It is a page that fills the window, not a box, so it opens over a box too. Esc goes back to what was there. |
| Ctrl+C | Leaves the program; with changes pending or a test, asks first |

- In a field and in a filtered list, `c` and `?` are written as letters. "Program" also has the colors, the panel and the help, so nothing needs those keys.
- Going back to a panel that is hidden shows it.
- The last row shows only the keys that do something at that moment.
- A box that opens by itself ignores the keys pressed before it was drawn.
- A key answers at once. If its work takes time, the progress says so.

**Not here:** letters or numbers to open a section, vim keys, a mouse, sounds, animations, and messages that vanish by themselves.

## Accessibility Floor

No formal standard was asked for. The floor is legibility:

- Every text has a contrast of 4.5 or more in both sets of colors ([the table](DESIGN.md#colors)).
- No color speaks alone: a sign or a word goes with it.
- The alignment's figures are 10 rows tall in a window of 98×29, to be read from two meters [ASSUMPTION: the maintainer tries it at the tower].
- The terminal's cursor goes with the focus, for readers that follow it.

## Responsive & Platform

| Window | What changes |
|---|---|
| 80×22 or more | The panel beside the content |
| Smaller, from 60×18 | No panel: going back from a section's first level, or Tab, shows it alone in the whole window (picture 13). The bar says "1 change". Tabs that do not fit become one: `← Waveform (1 of 4) →`. |
| 80×22 or more, in airView, Graphs, Alignment and the site survey | The panel starts hidden; Tab shows it, and the screen draws itself in what is left |
| Below what the big figures need | The alignment uses figures of one row |
| A window that changes size | Draws again in the same place, with the same focus and what was being written |

On Linux's text console the glyphs and the colors come from the fallback tables of [DESIGN.md](DESIGN.md#typography).

## Key Flows

### UJ-1 — Check and align at the tower

The maintainer, on the uConsole, with an antenna whose IP is unknown.

1. The program opens on the list. They choose "Search your network": nothing is sent before that.
2. The antennas appear as they answer. They choose one, and write the password.
3. Status opens by itself, live: both signals are the first thing in it.
4. They go back to the panel, down to Alignment, and press Enter. The panel hides, and two big figures fill the window.
5. The sun is in front: `c` turns the screen light.
6. **Climax:** they move the dish with both hands and read the figure from two meters, until what is missing to the best one reaches 0 dB.
7. Esc goes back. In airView they see whether the channel is clean. Esc in the panel disconnects, with nothing changed, and the list comes back with that antenna first.

Failure: the antenna stops answering while it moves. The figures stay, muted, with their age, and come back by themselves.

### UJ-2 — Change without losing the antenna

The maintainer, connected to an antenna in service.

1. In Wireless, Enter on the channel width opens its list. They choose 40 MHz.
2. The row gets `*` and `before: 20 MHz`. The bar says "1 change not applied", and goes on saying it in every section.
3. "Changes" in the panel shows each change, from what to what. "Test 3 minutes" is the first thing to do there.
4. A confirmation names the changes and their warnings. The program saves a backup on this computer and sends them. The bar counts down, and the box shows the link now beside the link before.
5. If the address, the port or the protocol moved, a progress says that it looks for the same antenna by its MAC.
6. **Climax:** the link is as good as before. They press Enter on "Keep", the yellow goes away, and the bar says "no changes".

Failure: the link falls and nobody can answer. The time runs out, the antenna goes back by itself, and the program says so. The change is still there, pending.

### UJ-3 — A freshly reset antenna

The maintainer, with a factory-default antenna, sometimes without internet.

1. The antenna says before any password that it waits for its first setup. A form opens in the whole window: country, language, and the new user and password.
2. Its terms are a long confirmation: they scroll to the end and accept.
3. Instead of the form, they can load a backup. The program follows the antenna to the backup's address.
4. **Climax:** Status opens with the antenna's new name in the bar. It is an antenna like any other.

Failure: the password breaks a rule of the antenna. The rule appears beside the field while it is written, before anything is sent.

### UJ-4 — From Python to Rust

It has no screens of its own. The list of picture 1 shows the same recent devices, as the data folder is the same (INV-5).

### UJ-5 — Try it without an antenna

Someone new, with the simulator running.

1. They write its address in the list, and the password that the simulator printed.
2. They go down the panel. The settings show their values and the live sections say what they are, without entering them.
3. They change the SSID, and see the bar turn yellow.
4. **Climax:** they test the change and do nothing. After three minutes everything is as before, and they trust it with a real antenna.

Failure: nothing answers at that address. The message says so, and the address is still written.
