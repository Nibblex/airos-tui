---
title: "Read-only connection: the screens"
template: ux-epic
version: 1.0.0
status: final
created: "2026-12-20"
updated: "2027-01-01"
sources: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, _bmad-output/initiative-rust-port/ux-system-rust-port/ux-system-rust-port.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, airos_tui/cli.py, airos_tui/screens/, airos_tui/device/status.py, airos_tui/device/stations.py, airos_tui/device/graphs.py, airos_tui/device/airview.py, airos_tui/device/tools.py, airos_tui/device/discovery.py, airos_tui/locales/es.json]
companions: [EXPERIENCE.md]
---

# Read-only connection: the screens

## Table of Contents

- [Context and inherited system](#context-and-inherited-system): what the UX system already settles; what this adds
- [Screens and IA](#screens-and-ia): the panel of E03's 0.x, and each surface
- [Flows and journeys](#flows-and-journeys): UJ-1 on these screens, another antenna, a wrong password
- [States and edge cases](#states-and-edge-cases): the matrix of each screen, and the edges this epic decides
- [Component and visual deltas](#component-and-visual-deltas): the alignment's colors, heading rows, forms
- [Microcopy and accessibility](#microcopy-and-accessibility): today's texts, and the new ones with their Spanish
- [Mockups and visual references](#mockups-and-visual-references): pictures E1 to E12
- [System impact and deferred](#system-impact-and-deferred): what goes back to the UX system; differences with the Python
- [Open questions](#open-questions)

## Context and inherited system

This designs the screens of [Read-only connection](../epic-read-only-connection.md) (E03): connecting, and every screen that only reads (CAP-3, CAP-4, CAP-5; UJ-1). It inherits the [UX system](../../../ux-system-rust-port/ux-system-rust-port.md) read-only: its [EXPERIENCE.md](../../../ux-system-rust-port/EXPERIENCE.md) for behavior, its [DESIGN.md](../../../ux-system-rust-port/DESIGN.md) for the look, and its pictures 1, 2, 9, 10, 11, 12 and 13, which are E03's screens. The [technical design](../arch-epic-read-only-connection/arch-epic-read-only-connection.md) binds what each screen sends (AD-49, AD-50, AD-52) and how a flow asks (C17).

- **The source of each screen** is airos-tui 2.1.3: its rows, labels, formats and messages are kept, read from `airos_tui/cli.py`, `airos_tui/screens/` and the `device/` modules that format them. Only the layout and the keys are new, and what [System impact and deferred](#system-impact-and-deferred) lists.
- **No `DESIGN.md` of this epic:** it adds no token. Its visual deltas are in [Component and visual deltas](#component-and-visual-deltas).
- **The epic has no requirements yet.** The product owner writes them from this design, and each one cites a section of [EXPERIENCE.md](EXPERIENCE.md).

## Screens and IA

**The panel of E03's 0.x:** Status, Stations (or Access point), Graphs, Alignment, airView; Tools; Program. The settings sections, "All keys" and "Changes" come with E04 to E08. The system's rule "only the sections that this version has" hides them, and leaves no gap.

| Surface | Reached from | Purpose | Covers | Behavior |
|---|---|---|---|---|
| Connect | Start; disconnecting | Recent devices, searches, an address | CAP-3, CAP-4; UJ-1 | [Connect](EXPERIENCE.md#connect) |
| A found device | Connect, Discovery from your PC | Its data before connecting | CAP-3 | [A found device](EXPERIENCE.md#a-found-device) |
| Connect to {target} | Connect | The unencrypted warning, the user and the password | CAP-4 | [Connecting](EXPERIENCE.md#connecting) |
| Just connected | Logging in | The first reads, the notices | CAP-4 | [Just connected](EXPERIENCE.md#just-connected) |
| The password, again | Any section, when the antenna refuses the session | Logging in again without leaving | CAP-4 | [Asked again for the password](EXPERIENCE.md#asked-again-for-the-password) |
| Status | The panel; after connecting | Device and link, live | CAP-5; UJ-1 | [Status](EXPERIENCE.md#status) |
| Stations, or Access point | The panel (airOS 8) | The stations and each one's data | CAP-5 | [Stations](EXPERIENCE.md#stations) |
| Graphs | The panel (airOS 8) | Capacity, throughput and latency, live | CAP-5 | [Graphs](EXPERIENCE.md#graphs) |
| Alignment | The panel | Both signals, big, against the best | CAP-5; UJ-1 | [Alignment](EXPERIENCE.md#alignment) |
| airView | The panel (airOS 8, where the board has it) | The spectrum, four views | CAP-5; UJ-1 | [airView](EXPERIENCE.md#airview) |
| Tools | The panel | Site survey, Device Discovery, ping, traceroute, speed test, discovery from your PC | CAP-3, CAP-5 | [Tools](EXPERIENCE.md#tools) |
| Program | The panel; Connect | Colors, panel, help, version | — | [Program](EXPERIENCE.md#program) |
| Disconnect | Esc in the panel | Back to Connect | CAP-4 | [Disconnecting and leaving](EXPERIENCE.md#disconnecting-and-leaving) |

**Today's menus that become something else:**

- Tools loses alignment and airView, which are sections.
- airView's menu of views becomes tabs.
- The settings menus of ping, traceroute and the speed test become forms, and today's final "Results" box goes: the results stay in place.
- The user's and the password's boxes become one form.

**Not here, by its owner:** first setup (E08); kicking and reconnecting (E04); choosing an access point of the site survey (E05); the buttons of the notices just after connecting (E04, E08); the daily check for a new firmware (E08).

## Flows and journeys

[Key flows](EXPERIENCE.md#key-flows) has UJ-1 step by step on these screens, and connecting to another antenna from Tools.

- **UJ-1, check and align at the tower:** a search, the found device's data, the password, Status. Then Alignment, then airView and disconnecting. Its climax: the figure stays green and reads "0 dB below the best" as the dish reaches its peak. Its failure, a wrong password, brings the form back with the reason beside the password.
- **Another antenna:** Tools, Device Discovery, a device, "Connect". IF this computer does not reach it, THEN a notice, and the session goes on.
- **Recovering:** each error of connecting ends in the list with the address kept. Each failure of a live section keeps its data, muted, and comes back by itself. A session that the antenna refuses asks for the password over the section.

## States and edge cases

[EXPERIENCE.md, State patterns](EXPERIENCE.md#state-patterns) has the matrix: first reading, empty, no answer, access refused, and the other states of each screen. [Lists in a narrow window](EXPERIENCE.md#lists-in-a-narrow-window) says what each list drops first. The edges that this epic decides:

- **airOS 6:** Status with its own link rows; Alignment with the local side only; Tools with the discovery from your PC only. What is not there is not shown, and the help names it with today's sentence.
- **No link, several links:** Status and Alignment say so in today's words. With two stations or more, Alignment and Graphs ask which one first. Status shows how many, with today's list of connected devices.
- **A search or a scan that the user stops:** what answered stays. Today nothing stops them but Ctrl+C, which ends the program.
- **A read that fails while connecting:** the status or the configuration sends the user back to the list with a notice. The limits and `/api/warnings` fail in silence, and test mode with a notice, as today.
- **Nobody answers a live section:** the system's state, with the seconds since the last answer (system picture 9).
- **The antenna refuses the session:** the password over the section; Esc stops a live section's readings, with "Access denied" (AD-49).
- **A device that waits for its first setup:** its data say so, and this version offers no "Connect".

## Component and visual deltas

No new token or component. These are behaviors of existing ones, for this epic:

- **The alignment's figures** take `{colors.ok}` or `{colors.warn}` by how far they are below the best, and their meter has no dBm scale: [Alignment](EXPERIENCE.md#alignment) has the rule.
- **Status's meters** are filled by the same rule, and take no color: Status has no best.
- **A list with columns** (Stations, the site survey) has a heading row in `{colors.muted}`. Today's lists have none.
- **The site survey's mark** is `+`, as `*` says "changed" in this program.
- **The login form:** Enter in "Password" presses "Connect" (the maintainer, 2026-12-20). In the system's forms, Enter in the last field moves to the button.
- **A tool's form** has "Start" in place of "Accept". The speed test's password field shows `•` when it keeps one, where the system's password field has no value before.
- **Sparklines** follow [Graphs](EXPERIENCE.md#graphs); the console font draws them with the system's fallback.

## Microcopy and accessibility

- Every text is today's msgid where today has one: titles, labels, formats, empty states and errors. Its Spanish is already in the catalog. Each section of [EXPERIENCE.md](EXPERIENCE.md) marks the ones that are **new**.
- A form's label is today's prompt without its colon or its value: "Packet Count" stands for "Packet Count:" and "Packet Count: {count}". A label that today's catalog lacks is a new msgid, as the AGENTS.md pitfall says: `tr()` of a fragment stays in English.
- A group heading that today draws as `── {text} ──` keeps its msgid, and the program draws it as the system's heading. "── This device ──" is the heading "This device", in the catalog's words.
- A section's sentence beside the panel, and its help, are today's menu entries and introductions ([Foundation](EXPERIENCE.md#foundation)). A help that names what is in the antenna's web uses today's "On airOS 6 … is in the device's web" sentences.
- Buttons have verbs, as the system asks. Today's "Yes" and "No" become, for example, "Connect over HTTP" and "Do not connect", or "Forget them" and "Keep them".
- The new texts, all to add to the Rust's catalog with their Spanish:

| Where | English | Spanish |
|---|---|---|
| `--help`, until E04 | Finds Ubiquiti airMAX antennas (airOS 8 and 6), connects to them and shows their status. This version changes nothing in them. | Encuentra antenas Ubiquiti airMAX (airOS 8 y 6), se conecta a ellas y muestra su estado. Esta versión no cambia nada en ellas. |
| Panel | Alignment · Program | Alinear · Programa |
| Connect | Recent devices · Found on your network: {count} · {age} · Other ways | Recientes · Encontradas en tu red: {count} · {age} · Otras formas |
| Connect | Found on {where}: {count} · {age} | Encontradas en {where}: {count} · {age} |
| Connect | {seconds} s left | faltan {seconds} s |
| Connect | The active search also finds antennas with discovery off: it asks each address for its web, without a user or password. | La búsqueda activa encuentra también las antenas con el descubrimiento apagado: pregunta a cada dirección por su web, sin usuario ni contraseña. |
| Connect | Where · Search | Dónde · Buscar |
| Connect | Program: colors and help | Programa: colores y ayuda |
| Connect | Enter asks for the password of {user} at {address}. | Intro pide la contraseña de {user} en {address}. |
| Connect | The address and the user are remembered, never the password. | Se recuerdan la dirección y el usuario, nunca la contraseña. |
| Bar | not connected · {count} stations | sin conexión · {count} estaciones |
| Ages | {seconds} s ago · {minutes} min ago | hace {seconds} s · hace {minutes} min |
| A found device | It waits for its first setup (country, language and its terms, and the administrator). This version cannot do it yet: use its web, or airos-tui 2.x. | Espera su primera configuración (país, idioma y sus términos, y el administrador). Esta versión todavía no la hace: usa su web, o airos-tui 2.x. |
| A found device | It still has the factory user and password. This version cannot set new ones yet: use its web, or airos-tui 2.x. | Conserva el usuario y la contraseña de fábrica. Esta versión todavía no puede poner otros: usa su web, o airos-tui 2.x. |
| Forgetting | Forget them · Keep them | Olvidarlos · Conservarlos |
| Connecting | Connect over HTTP · Do not connect | Conectar por HTTP · No conectar |
| Connecting | {target} waits for its first setup. This version cannot do it yet: use its web, or airos-tui 2.x. | {target} espera su primera configuración. Esta versión todavía no la hace: usa su web, o airos-tui 2.x. |
| Connecting | Connect to {target} · Password | Conectar con {target} · Contraseña |
| Connecting | Logging in as {user}… | Entrando como {user}… |
| Just connected | Got it (the system's) | Entendido |
| Just connected | This version cannot keep or revert it yet: if nobody keeps it in its web, the antenna goes back by itself when the time is over. | Esta versión todavía no puede mantenerlos ni deshacerlos: si nadie los mantiene en su web, la antena vuelve sola a lo de antes cuando se acabe el tiempo. |
| Just connected | This version cannot apply or discard it yet: use its web. | Esta versión todavía no puede aplicarlo ni descartarlo: usa su web. |
| Just connected | Its web shows it each time until it is dismissed there, and so does this program. | Su web lo muestra cada vez hasta que se descarta allí, y este programa también. |
| Status | Link | Enlace |
| Status | {count} stations connected: their list is in Stations. | {count} estaciones conectadas: su lista está en Estaciones. |
| Status | ↓ {count} more lines · ↑ {count} lines before | ↓ {count} líneas más · ↑ {count} líneas antes |
| Live sections | No answer for {seconds} s. Still trying. | Sin respuesta desde hace {seconds} s. Sigo intentándolo. |
| Stations | Capacity ↓ | Capacidad ↓ |
| Alignment | {n} dB below the best | a {n} dB de la mejor |
| Alignment | Green: 2 dB or less below the best signal since this section opened. Yellow: 3 dB or more below it. | Verde: 2 dB o menos por debajo de la mejor señal desde que abriste esta sección. Amarillo: 3 dB o más por debajo. |
| Tools | Discovery from your PC | Descubrimiento desde tu PC |
| Site survey | Signal/noise · Encryption | Señal/ruido · Cifrado |
| Site survey | {count} access point(s). + = this station can connect to it (airMAX, visible SSID, a mode and a width it can use). | {count} punto(s) de acceso. + = esta estación puede conectarse (airMAX, SSID visible, con un modo y un ancho que puede usar). |
| Traceroute, speed test | Resolve IP Addresses · Duration (seconds) · Remember credentials for this session | Resolver las direcciones IP · Duración (segundos) · Recordar las credenciales en esta sesión |
| Program | The colors, the panel, the help and the version. | Los colores, el panel, la ayuda y la versión. |
| Program | Colors: dark · Colors: light · Panel: shown · Panel: hidden · Help · Version: airos-tui {version} | Colores: oscuros · Colores: claros · Panel: visible · Panel: oculto · Ayuda · Versión: airos-tui {version} |
| Disconnecting | Disconnect from {name}? · Disconnect · Stay · Disconnecting… | ¿Desconectar de {name}? · Desconectar · Quedarme · Desconectando… |

- **Accessibility:** the system's floor holds. The alignment's colors always come with their words. The terminal's cursor goes with the focus, also in the tools' forms.

## Mockups and visual references

[mockups/screens.txt](mockups/screens.txt) has twelve pictures in the style of the system's, at 98 columns, with data of the simulator and some filler. A generator drew them, so their columns are exact. They have no colored copy: their colors are the system's tokens, as [Component and visual deltas](#component-and-visual-deltas) says. EXPERIENCE.md wins over them.

| Picture | Shows | Linked from |
|---|---|---|
| E1 | A found device's data, before connecting | [A found device](EXPERIENCE.md#a-found-device) |
| E2 | The search found nothing | [Searching](EXPERIENCE.md#searching) |
| E3 | The user and the password, after a wrong one | [Connecting](EXPERIENCE.md#connecting) |
| E4 | Status, further down | [Status](EXPERIENCE.md#status) |
| E5, E6 | Stations; one station | [Stations](EXPERIENCE.md#stations) |
| E7 | Graphs | [Graphs](EXPERIENCE.md#graphs) |
| E8 | Tools | [Tools](EXPERIENCE.md#tools) |
| E9 | The site survey, on a station | [Site survey](EXPERIENCE.md#site-survey) |
| E10, E11 | Ping's form; ping running | [Ping, traceroute and speed test](EXPERIENCE.md#ping-traceroute-and-speed-test) |
| E12 | Just connected: a test going on | [Just connected](EXPERIENCE.md#just-connected) |

System pictures 1 (Connect), 2 (Status), 9 (no answer), 10 and 11 (Alignment), 12 (airView) and 13 (60×18) are E03's too. Where they differ from EXPERIENCE.md, [System impact and deferred](#system-impact-and-deferred) lists it.

## System impact and deferred

**For the UX system** (applied with this design, as the maintainer decided each one; the system is 1.1.0):

| What changes | Where |
|---|---|
| The open question of the alignment's yellow is settled: 3 dB | ux-system-rust-port.md, Open questions |
| Pictures 10 and 11 lose the meter's `-90 … -50` scale and the capacity in their last line | EXPERIENCE.md, its opening paragraph; the pictures keep them until they are drawn again |
| Picture 12's tab names are today's ("Waveform View", …) | The same paragraph |
| Picture 1's "Other ways" rows are today's, and the second-level searches come after a first search | The same paragraph |
| Esc in the panel disconnects and goes back to Connect | EXPERIENCE.md, Interaction Primitives, and UJ-1's step 7 |
| The site survey starts with the panel hidden too (the maintainer, 2027-01-01) | EXPERIENCE.md, Responsive & Platform |
| The open question of OQ-6 is answered: an airOS 6 over HTTPS has no state of its own (E03's AD-59) | ux-system-rust-port.md, Open questions |

**Differences with the Python** that this design brings, beyond those of the [technical design](../arch-epic-read-only-connection/arch-epic-read-only-connection.md#spine-impact-and-deferred). None changes a request (INV-1). Each goes to `docs/design.md` with the story that brings it:

| Difference | Decided |
|---|---|
| Disconnecting goes back to the connection list; today "Exit" ends the program | The maintainer, 2026-12-20 |
| The unencrypted warning is asked once for each address while the user tries passwords | The maintainer, 2026-12-20 |
| Esc in the user and password form goes back to the list, and an empty user has its reason; today Cancel, or an empty user, ends the program | The UX system ("Esc always goes back"); the maintainer, 2026-12-20 |
| Searches and scans can be stopped with Esc; today only Ctrl+C, which ends the program | The UX system (Progress); E03's AD-56; the maintainer, 2026-12-20 |
| The alignment says how far the signal is below the best, in words and in color | The UX system's picture; the threshold, the maintainer, 2026-12-20 |
| The notices just after connecting have "Got it" alone, which sends nothing. Today they ask, and the backup's and the firmware's come back until answered; their Esc sends nothing either | The UX system (Just connected); the maintainer, 2026-12-20 |
| Status opens with the link: both signals, their meters and the latency, which today's Status lacks. The rows that it gathers leave their groups | The UX system (picture 2); the maintainer, 2026-12-20 |
| `AIROS_PASSWORD` is used again after a session, and what was typed for an address is not used for another; today both go on to the next address until a login is refused | The maintainer, 2026-12-28 |
| With no recent device the program starts in the list; today, in the address box | The UX system (Connect); the maintainer, 2026-12-28 |
| A `recent.json` that cannot be removed is told in a notice, and the address box does not offer a device that was forgotten, unless it is the last one tried | The maintainer, 2026-12-28 |
| A found device that waits for its first setup offers no "Connect", and its note says so | The initiative (first setup is E08's); the maintainer, 2026-12-20 and 2026-12-29 |
| What was found stays after a connection and after a session, and a search stopped before anybody answered leaves the list as it was | The maintainer, 2026-12-29 |
| A place or ports that cannot be searched are told beside their field, with what was typed, and a bad `--target` in a notice alone | The UX system (Forms); the maintainer, 2026-12-29 |
| Stations and Graphs are not shown on airOS 6, and the help of Status says where they are; today both open a box that says it | The UX system (Not in this antenna); the maintainer, 2026-12-29 |
| Esc stops "Reading the stations…", and the last list stays, with its age, also when a reading fails | The maintainer, 2026-12-29 |
| Graphs offers every station, not the first 40, and a read that fails leaves its graphs in sight and goes on, also the first one | The maintainer, 2026-12-29 |
| In a narrow window the stations lose their IP, and a sparkline has 30 columns | This design; the maintainer, 2026-12-29 |
| Alignment and airView are sections of the panel, not rows of Tools. airView starts in its first view, and its chart takes the whole window; today's stops at 100 columns | This design |
| Ping, traceroute and the speed test ask for everything in one form, and their results stay in its place, with "Start" under them; today each setting has its box, and the results too | This design |
| The site survey has a heading row, and `+` where today has `*` | This design |
| A scan that fails or is stopped leaves the list of before, and a whole one that finds nothing empties it; today the first empties Device Discovery's list, and the second leaves the site survey's | The maintainer, 2026-12-29 for the stations and the searches |
| The search from this computer in Tools looks where the last one did, and shares what it found with the connection list; today it starts at `--target` each time, and forgets it | The maintainer, 2027-01-01 |
| On airOS 6, Tools has that search alone, and its help says where the others are; today each one is there, and opens a box that says it | The UX system (Not in this antenna) |
| Trying the web of another antenna shows a progress, which Esc stops, and where it is not reached the list that found it is back; today the screen stands still, and the search from this computer goes back to the menu | The UX system (Progress) |
| A lost read of the speed test's figures leaves its time as it was until the next one | Story 9's flow |
| A read of Alignment or of airView that fails leaves what they show in sight, muted, and goes on, also the first one. Today the error of Alignment takes its place, and the first one of each goes back to the menu | The UX system (No answer, in a live section); the maintainer, 2026-12-29 for Graphs |
| Alignment offers no station without a MAC; today it offers it, and then aligns the first one | As Graphs |
| airView is not shown on airOS 6, and the help of Status says where it is; today a box says it | The UX system (Not in this antenna); the maintainer, 2026-12-31 |

**Deferred:**

| What | Owner | When |
|---|---|---|
| The buttons of the notices just after connecting | E04, E08 | Their epics |
| Kicking and reconnecting stations | E04 | Its `ux-epic` |
| Choosing an access point of the site survey | E05 | Its `ux-epic` |
| First setup, and the daily check for a new firmware | E08 | Its `ux-epic` |

## Open questions

| Question | Who | Needed by |
|---|---|---|
| Are the big figures readable from two meters at the tower, and the 16 colors on a real text console? | The maintainer, with E03's first binary | Answered on 2027-01-01, on the simulator: all seems to look well, and the figures keep their size |
