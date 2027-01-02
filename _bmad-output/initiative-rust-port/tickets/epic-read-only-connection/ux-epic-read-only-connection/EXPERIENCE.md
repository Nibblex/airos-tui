---
name: airos-tui, read-only connection
status: final
updated: "2026-12-31"
sources: [../../../ux-system-rust-port/EXPERIENCE.md, ../../../ux-system-rust-port/DESIGN.md, ../arch-epic-read-only-connection/arch-epic-read-only-connection.md, ../epic-read-only-connection.md]
---

# Read-only connection: how its screens behave

The [system's EXPERIENCE.md](../../../ux-system-rust-port/EXPERIENCE.md) holds for every screen here, and its [DESIGN.md](../../../ux-system-rust-port/DESIGN.md) gives the look. This document adds what E03's screens show and do. The pictures are in [mockups/screens.txt](mockups/screens.txt), "picture E3" being the third; the system's are "picture 3". This document wins over any picture.

"As today" means as airos-tui 2.1.3 does, with its words (`airos_tui/cli.py`, `airos_tui/screens/`, `airos_tui/device/`). Each text in quotes is today's msgid unless marked **new**; a new text gets its Spanish in the catalog of the Rust (`airos-tui-catalog`), as the [main document](ux-epic-read-only-connection.md#microcopy-and-accessibility) lists. What each screen sends is today's (INV-1), but for the differences that the [technical design](../arch-epic-read-only-connection/arch-epic-read-only-connection.md#spine-impact-and-deferred) lists.

## Foundation

- E03 shows what the antenna says and sends nothing that changes it. A row or a button that would write comes with its epic, and until then it is not shown.
- What this antenna or this version does not have is not shown (the system's "Not in this antenna"). The help of the section names what is in the antenna's web instead, with today's sentence ("On airOS 6 the site survey is in the device's web (Tools).", and the like).
- On airOS 6 the stations and the graphs are named in the help of Status (the maintainer, 2026-12-29), and airView too, as the Java application of its web that it is there (the maintainer, 2026-12-31).
- airOS 6 has Status, Alignment and, in Tools, the search from this computer. Stations, Graphs, airView, the site survey, Device Discovery, ping, traceroute and the speed test are airOS 8's, as today.
- The sentence that a section shows beside the panel, before it is entered, is today's entry of the menu that opened it ("Device and link status", "Graphs: capacity, throughput and latency, live", "Align the antenna: the signal of the link, live", and the like). Its `?` help is that sentence, today's introduction of the screen, and the keys that the screen has. Status shows its last status there instead, muted, with its age, as the system's table says (the maintainer, 2026-12-28). Stations shows its last list with its age or, before the first one, the sentence that it has over its list: today's entry promises to kick and to reconnect, which come with E04 (the maintainer, 2026-12-29).

## Connect

The list before connecting (system picture 1). It sends nothing until the user chooses an antenna or a search.

| Group | Rows | Enter |
|---|---|---|
| **new** "Recent devices" | Up to 10, newest first: the address, and the user when it has one | Connects with that address and user |
| **new** "Found on your network: {count} · {age}" | After a search, each antenna found, as today's row (`discovery_line`): IP, name, model, mode, airOS version, and `⚠` with its warning. `{count}` is a number, or today's "none"; `{age}` is **new** "{seconds} s ago" or **new** "{minutes} min ago". Where another place was searched, the title is **new** "Found on {where}: {count} · {age}" (the maintainer, 2026-12-29) | Opens its data (picture E1) |
| **new** "Other ways" | "Another address…"; "Search for antennas on your network (no user or password)" before any search, "Search again" after one; after a search, "Search at an address: an IP, a range (10.3.0.0/24) or a broadcast" and "Active search: each address's web (even with discovery off)"; "Forget these devices", with recent devices only; **new** "Program: colors and help" | Each opens what its name says |

- System picture 1 drew "Other ways" with other words: the rows are today's, as this table lists them.
- "Search again" searches where the last search did: the network, `--target`, or the place given to "Search at an address", as today. The other two searches come after a first one, as today's discovery screen offers them only there. A first search whose place is refused, as a bad `--target`, counts as one (the maintainer, 2026-12-29).
- The group "Found on your network" appears after the first search. A search again replaces it and forgets what the active search added, as today. It stays, with its age, after a connection and after a session (the maintainer, 2026-12-29).
- With no recent devices and nothing found, the list has only "Other ways", and the focus is on "Another address…".
- The help line of a recent device says **new** "Enter asks for the password of {user} at {address}." and, always, **new** "The address and the user are remembered, never the password." It says the second one alone where Enter asks for no password, as `AIROS_PASSWORD` is there, or gives no user (the maintainer, 2026-12-28).
- The help line of a found device is today's sentence of the list, "{count} device(s) on {where}. Choose one to see its data; no user or password needed.", with today's legends ("⚠ = it waits for its first setup.", and the like).
- `DEVICE` on the command line skips the list and connects at once. `--target` and `--ports` start the searches there, as today.

### Searching

- A search is a progress in place of the group "Found on your network", with today's text, "Looking for Ubiquiti antennas on {where} (about {seconds} s)…", and the seconds that are left, **new** "{seconds} s left".
- While it runs, only Esc, `?`, `c` and Ctrl+C act: nothing else is sent meanwhile, as today. Esc stops it (**new**: today only Ctrl+C, which ends the program), and what answered stays. IF nobody had answered yet, THEN the list is as it was before that search (the maintainer, 2026-12-29).
- With nothing found, the group says today's "No airOS antenna answered on {where}." and its reasons: `NO_IPV4`, or the hint of why nobody answered, and the hint of the active search when it was not done, without the key that today's names (picture E2). Where all of it does not fit with "Other ways", the group has its first sentence alone, and `?` the rest; `NO_IPV4` stays (the maintainer, 2026-12-29).
- Searching at an address opens a value box with today's text, starting with the last place searched. A bad place shows its reason beside the field, in today's words, and searches nothing.
- The active search opens a form with both of today's fields at once: where, and the ports (`443, 80`, or `--ports`, or the last used). Their reasons go beside each field. Its progress shows today's texts ("Asking {total} addresses for their web: {done} done…", and its second round) over a meter of `done` of `total`. Esc stops it (**new**). Its notes come after it, in a notice.

### A found device

A page in place of the list, with its data as today (`format_discovered`): name, model, firmware, mode, up for, MAC, web, addresses, replied from, and then today's notes. Two buttons: "Connect" (focus) and "Back".

IF it waits for its first setup or keeps its factory password, THEN a **new** note says so in place of today's, whose "connecting to it does it" is not true of this version (the maintainer, 2026-12-29): "It waits for its first setup (country, language and its terms, and the administrator). This version cannot do it yet: use its web, or airos-tui 2.x.", or "It still has the factory user and password. This version cannot set new ones yet: use its web, or airos-tui 2.x.". The page does not say that this computer can connect, and only "Back" is there. E08 brings first setup.

### Writing an address

A value box with today's text and the same forms (IP, name, `IP:port`, IPv6, `http://…`, `https://…`). It starts with the last address tried, else the newest recent device, else `192.168.1.20`. Empty means "search your network", as today.

### Forgetting the recent devices

A confirmation with today's text, "Forget the {count} recent device(s)? ({path} is removed.)". Buttons **new** "Forget them" and **new** "Keep them", with the focus on "Keep them", as today's default is No. IF the file cannot be removed, THEN a notice, "Error", says why and the list stays; today the program ends with a traceback (the maintainer, 2026-12-28).

### Connecting

1. A progress, "Connecting to {target}…". Esc stops what comes after the request under way, and the list comes back.
2. IF only HTTP answers and nobody asked for it, THEN a warning confirmation with today's title and text, "Unencrypted connection", before any password.
   - Buttons **new** "Connect over HTTP" and **new** "Do not connect", with the focus on "Do not connect". "Do not connect", or Esc, goes back to the list, with the address box starting with that address, as today.
   - It is asked once for each address while the user tries passwords there (the maintainer, 2026-12-20). The program still probes the antenna again before each try, as today.
3. IF the antenna waits for its first setup or keeps its factory password, THEN a notice says **new** "{target} waits for its first setup. This version cannot do it yet: use its web, or airos-tui 2.x." and the list comes back.
4. The user and the password in one form, **new** "Connect to {target}" (picture E3), with the buttons "Connect" and "Back".
   - "User" starts with `-u`, the recent device's user, the user of the session before, or `ubnt`. **new** "Password" is a password field, empty. The focus starts on the password when the user is known.
   - Enter in "Password" presses "Connect" (a delta of the system's forms, for logging in; the maintainer, 2026-12-20).
   - An empty "User" has today's "User is required" beside it, and nothing is sent.
   - Its help line is today's "The password is asked on screen or taken from AIROS_PASSWORD."
   - `AIROS_PASSWORD` is there for each connection until an antenna refuses it, and again after each session. What was typed for an address is never used for another (the maintainer, 2026-12-28).
   - On the first try, `AIROS_PASSWORD` is the password, as today. With the user known (`-u`, or the recent device's), the form is skipped. Without it, the form asks the user, with the password field already filled.
5. Logging in shows the progress of step 1, with **new** "Logging in as {user}…".

| Outcome | What the user sees |
|---|---|
| The login is refused | The form again, after the antenna was probed again. The user stays; the password is empty, with today's reason beside it: "Wrong user or password.", "Wrong user or password ({detail}).", "The device refused access: {error}", "The device rejected the request (read-only user?).", "The device did not accept the session after logging in.", or airOS 6's first-boot texts. No limit of tries, as today. |
| A connection error, a TLS error, an address that is not one | A notice with today's title, "Connection error", and its text. Then the list, with the address box starting with that address. |
| Esc in the form | The list (**new**: today Cancel ends the program) |
| Logged in | [Just connected](#just-connected) |

## Just connected

1. A progress, "Reading the device's status and configuration…", over the panel already drawn with `…` in its values.
2. The notices, one after another and in today's order, each with the system's "Got it" alone in this epic. "Got it" sends nothing, as today's Esc on them sends nothing. The system's table [Just connected](../../../ux-system-rust-port/EXPERIENCE.md#just-connected) says which buttons come later.

| Order | Notice | Its text in E03 |
|---|---|---|
| 1 | Repeated keys | Today's |
| 2 | Notes | Today's lines |
| 3 | A test going on | Today's first part, with the short status and the time left; then **new** "This version cannot keep or revert it yet: if nobody keeps it in its web, the antenna goes back by itself when the time is over." (picture E12) |
| 4 | A backup waiting | Today's first part; then **new** "This version cannot apply or discard it yet: use its web." |
| 5 | An emergency | Today's text but for its last line, which becomes **new** "Its web shows it each time until it is dismissed there, and so does this program." |
| 6 | A firmware waiting | Today's first part; then the same **new** sentence as a backup waiting |

3. Status opens by itself.

- IF reading the status or the configuration fails, THEN a notice with the error, and the list (the maintainer, 2026-12-20; today the program ends with status 1).
- A failed read of the limits or of `/api/warnings` shows nothing, as today. A failed read of test mode is a notice with today's title, "Error", and the next notices follow, as today.
- The daily check for a new firmware comes with E08: the 0.x does not send it.

## Asked again for the password

After connecting, the program logs in again by itself once when the session is lost, as today. What the user sees when that fails (the technical design's AD-49, the system's "Session ended"):

- IF the antenna refuses that login, THEN a password box over the open section, with today's "Password of {user} on {target}:". The section reads nothing while it is open.
- Enter logs in with it, with the requests of connecting's login, and the read goes on.
- Esc, or a second refusal, is today's notice "Access denied" with its error. A live section then stops its readings: its last data stays, muted, with "Access denied" in place of the line of seconds, and it sends nothing until it is entered again (the maintainer, 2026-12-20).
- A request that the antenna rejects right after a fresh login is today's "The device rejected the request (read-only user?).". In a screen that is not live it is the notice "Access denied". In a live section it is the system's no-answer state with that text, and it goes on trying, as today.

## Status

The section of system picture 2, live: it reads the status every second while open. Picture E4 shows the rest of it.

- Every row of today's Status is in it, once. The groups go in this order:
  1. **"Link with {name}"**, on airOS 8 with exactly one station; `{name}` is today's, the other end's name or MAC. Its rows:
     - "Local signal" and "Remote signal", each with its meter. They are new in Status, read from the same `status.cgi` (system picture 2).
     - `CINR`, "Noise floor", "Capacity ↓/↑" and "Distance", with "Distance (coord.)" and today's `⚠` lines. They leave "── Wireless ──" (the maintainer, 2026-12-20).
     - "Latency", new in Status (the station's `tx_latency`).
     - "Connection Time", which leaves "── Wireless (the other end) ──".
  2. **Several links**: on airOS 8 with two stations or more, in place of the first group, "Link" with **new** "{count} stations connected: their list is in Stations." and then today's "── Connected devices ──", up to 40. That group goes there too on airOS 6 and with the radio off, whenever today shows it (the maintainer, 2026-12-28).
  3. **"Link"** (**new**), on airOS 6 when "Connected links" is 1 or more: today's airOS 6 rows "Signal" with its meter, `CCQ`, "TX / RX rate", "airMAX quality/cap." or "Capacity ↓/↑", and "Distance". They leave "── Wireless ──".
  4. Today's "── Wireless ──", with what is left of it.
  5. **"Device"**: today's device rows, which today have no heading.
  6. Today's "── Ethernet ──", "── GPS ──", the other end ("── The other end: {name} ──", then its three groups), and "── IP addresses ──", only when today shows them.
- A meter is filled as Alignment's, by the RSSI out of 36. Status has no best, so its meters and values take no green or yellow: the meters are in `{colors.ink}`, up to 40 columns wide. Today's `⚠` lines are in `{colors.warn}` (the maintainer, 2026-12-28).
- A row keeps today's label and format. Two rows go side by side where the content has 70 columns or more and both values fit their half; else one per row.
- Status scrolls with ↑↓, with the system's marks, **new** "↓ {count} more lines" and **new** "↑ {count} lines before". The values change in place, and the scroll stays where it was.
- With no link, the first group says today's "No link: the device is not connected (to an access point, or no station is connected to it). The signal shows up as soon as there is one." With the radio off there is no group of the link, as "── Wireless ──" says so (the maintainer, 2026-12-28).

## Stations

airOS 8 only. On an access point the section is "Stations"; on a station it is "Access point" and lists the one it is connected to, as today.

- Entering reads the status twice, a second apart, with today's "Reading the stations…". It is not live, so the bar shows no signal in it (the maintainer, 2026-12-29; pictures E5 and E6 have one).
- Esc stops that reading (**new**: today only Ctrl+C, which ends the program). The last list stays, with its age; with none, the focus goes back to the panel. A reading that fails does the same, with its notice (the maintainer, 2026-12-29).
- A list with a heading row (**new**): "Name", `MAC`, "Signal", **new** "Capacity ↓", `IP` (picture E5). Rows in the status's order, with today's formats.
- Above it, today's sentence: "{count} station(s) connected. Choose one to see its data.", "The access point this station is connected to.", "No station is connected." or "Not connected to an access point.".
- Its last row is today's "Read them again". Kicking and reconnecting come with E04, and until then no row offers them.
- Enter opens a station's data in the same place (picture E6), with today's three groups and rows, two side by side as in Status. It is the data of the last read. The heading says "Stations · {name} · {age}", with `{age}` as "{seconds} s ago".

## Graphs

airOS 8 only. Live, with the panel hidden at first.

- With two stations or more, a list first: today's "Which station, as the other end?", each row its name and MAC, with every station: today's has the first 40 (the maintainer, 2026-12-29). The choice holds while the section is open. Esc goes back to the panel. IF the status that says which stations there are fails, THEN the section says so as in any other reading, and goes on trying (the maintainer, 2026-12-29).
- Two groups, today's "── This device ──" and "── The other end: {name} ──", each with today's five rows: label, a sparkline, and the last value (picture E7). The other end shows only with a station.
- The sparkline has 40 columns, or 30 where the content has fewer than 69 (the maintainer, 2026-12-29); each column is the highest of its points, from today's 120. Capacity and throughput share the scale of each direction, as today. Today's note goes under them.

## Alignment

Live, with the panel hidden (system pictures 10 and 11). Its heading is today's "Link with {name}".

- With two stations or more, a list first: today's "The link to align:", rows `{name}  ({mac}, {signal} dBm)`. One station, or a station's access point, needs no list.
- One big figure for each side, today's "Local signal" and "Remote signal". airOS 6 has the local one only.
- Under each figure, its meter, filled as today's bar and as the web: the RSSI out of 36 (the maintainer, 2026-12-20). The meter takes the whole width of its side. It has no dBm scale under it.
- Under the meter: today's "best {signal}", the highest signal of this side since the section opened, and **new** "{n} dB below the best".
- The figure, its meter and the second line are in `{colors.ok}` while `n` is 2 or less, and in `{colors.warn}` from 3 (the maintainer, 2026-12-20). The words say it too. The first reading is its own best, so it starts green. Its help says **new** "Green: 2 dB or less below the best signal since this section opened. Yellow: 3 dB or more below it."
- Then today's chains line for each side, and today's two warnings, each with `!` in `{colors.warn}`: the chains that differ by more than 5 dB, and a signal above -25 dBm.
- The last line is today's: "noise floor {noise}" and "CINR RX/TX {rx} / {tx} dB". System pictures 10 and 11 add the capacity; it is not shown, as today.
- Without a link, today's "No link: …" sentence in place of the figures. The best values stay for when it comes back.
- The big figures need 25 rows of content, and 40 columns for each side, 4 apart: a window of 98×29 has them, with the panel hidden. Below that, or where a signal of three digits does not fit, the figures are of one row (system), with the remote side under the local one and each line whole at 60×18 (the maintainer, 2026-12-31).

## airView

airOS 8 only, where the board has it, as today. Live, with the panel hidden (system picture 12).

- Four tabs, as today's four views: "Waveform View", "Waterfall View", "Minute Peak" and "Hour Average" (the maintainer, 2026-12-31). With "Ambient Noise Level: " before the last two, as today's menu has them, a window of 98 would always show one tab alone; those words are in the title of both views, as today. What each view is, today's entry of the menu such as "Waterfall View: its last 24 reads, the newest at the bottom", is in the help, with no line of its own under the chart. System picture 12's tab names are not today's, and go.
- ←→ changes the view; it sends nothing, and the reading goes on (the maintainer, 2026-12-20).
- Each view keeps today's title, legend, axes and glyphs. The title takes the age of a muted chart. The chart takes the width and the height that are left.
- Today's messages take the place of the chart: airView turned off, the management radio on (with its time), airView not running, "Waiting for its first data…", "Gathering data... This may take up to 1 hour to populate.". As it is entered, any of the first three ends its readings until it is entered again, as today's box. While it is open, they go on, as today, and the chart comes back by itself (the maintainer, 2026-12-26).
- A failed read is the system's [No answer, in a live section](../../../ux-system-rust-port/EXPERIENCE.md#state-patterns).

## Tools

A list, as today's menu but for alignment and airView, which are sections (picture E8). Above it, today's "The tools of the web, and the discovery from your PC."

- Its rows are today's titles of each tool: "Site survey", "Device Discovery", "Network Ping", "Traceroute", "Speed Test", and **new** "Discovery from your PC".
- The help line of each is today's entry of the menu, such as "Ping: the device pings an address".
- On airOS 6 only the last row shows. The help names the others with today's sentences ("On airOS 6 the site survey is in the device's web (Tools).", and the like).

A tool opens in the same place, its heading "Tools · {tool}". What it was given stays for the session, as today, also when its form is left with Esc. Beside the panel, Tools shows its list, as the system's table says.

### Site survey

- Entering starts the scan, as today. A progress with today's text, "Scanning for access points (it takes about half a minute)…", and the seconds. Esc stops it (**new**).
- The panel hides as it opens, until Tab shows it or the focus goes back to it (the maintainer, 2027-01-01): at 98 columns beside it, the SSID would have 7 in English and 10 in Spanish. Picture E9 shows the panel.
- A list with a heading row (**new**): `SSID`, **new** "Signal/noise", "Frequency", "Mode", **new** "Encryption", `MAC`. Strongest first, as today (picture E9). The last row is today's "Scan again".
- On a station, today's `*` becomes `+`, as `*` says "changed" in this program. The sentence above the list is **new** "{count} access point(s). + = this station can connect to it (airMAX, visible SSID, a mode and a width it can use)."; on an access point, today's "{count} access point(s).".
- Enter opens an access point's data, today's seven rows. Choosing one to connect to comes with E05, and until then no button offers it.
- Today's "No scan results." is the empty state, also after a list. A failure is a notice, as today, and the list before it stays, as when Esc stops a scan that had found nothing. With no list before it, the program goes back to the list of Tools.

### Device Discovery

- Entering scans, as today: a progress with "Scanning, please wait..." and the seconds. Esc stops it between two of its three requests.
- A list by IP, `→` on this device, with today's sentence and legend, and today's "Scan" as its last row. Today's "No devices found." is the empty state, and a failure or a stop is as in the site survey.
- Enter opens a device's data, as today. "Connect" is there when today offers it: see [Connecting to another antenna](#connecting-to-another-antenna).

### Ping, traceroute and speed test

A form with today's settings, all at once (picture E10), and two buttons: "Start" (focus) and "Back".

| Tool | Fields, with today's defaults and checks |
|---|---|
| Ping | "Destination IP"; "Packet Count" (5); "Packet Size" (56) |
| Traceroute | "Destination Host"; **new** "Resolve IP Addresses" (no) |
| Speed test | "Destination IP"; "User"; **new** "Password"; "Remote Web Port" (80); "Direction" (Duplex); **new** "Duration (seconds)" (30); **new** "Remember credentials for this session" (no) |

- "Destination IP" is a field with a list, as today's picker. Enter on it asks the antenna for `ipscan.cgi`, each time, and opens the list: today's "specify manually" first, then its addresses. Meanwhile, a progress says today's "Scanning, please wait...", and Esc stops it.
- "specify manually", or a `ipscan.cgi` that fails or gives no address, makes it a text field with the cursor in it, as today.
- "Start" with "Destination IP" empty opens its list, as today, before it looks at the other fields, and goes on once an address is chosen there. With "Destination Host" empty, the cursor goes there. In the speed test, with "User" or "Password" empty, the focus goes to the first empty one, as today asks them in that order.
- Each other field has today's check, and its reason beside it. "Start" waits until no field has one.
- With "Remember credentials…" set to yes, the speed test's password field shows `•` for the password it keeps (a delta of the system's password field).
- Running, the same place shows today's live text (picture E11): the table of ping or traceroute growing, or the speed test's figures. Esc stops it, as today's any key; the speed test then sends its stop, as today.
- At the end the results stay, with today's summary, those of ping and traceroute under today's "Results · {destination}", and the form's buttons come back under them: "Start" runs it again with the same settings, and "Back" goes to the form. Today's separate "Results" box goes.
- Leaving the speed test forgets its user and password unless "Remember credentials…" is yes, as today.

### Discovery from your PC

- Entering searches at once, as today: where the connection list's "Search again" would or, with no search before, at `--target` or on this computer's networks. The connection list and this tool share what was found, its places and its ports (the maintainer, 2027-01-01).
- It behaves as [the list's searches](#searching), on a thread of its own: the session goes on, and sends nothing meanwhile (the maintainer, 2027-01-01).
- The rows are the group "Found on your network", with `→` on this session's antenna, and then "Search again", "Search at an address: …" and "Active search: …".
- It has no recent devices, no "Another address…", no "Forget these devices" and no "Program".
- Enter on this session's antenna shows its data and today's "You are connected to this device.", with "Back" only.
- Today's sentence and its legends, with "→ = the device you are connected to.", are the help line of the group.

### Connecting to another antenna

- "Connect" on a device first checks that this computer reaches its web (today's `reachable`). Meanwhile, a progress says today's "Connecting to {target}…", and Esc stops it. IF it does not, THEN a notice with today's text, and the session goes on.
- Then the session ends without asking, as today with no changes, and as when [disconnecting](#disconnecting-and-leaving). [Connecting](#connecting) starts with that address and the user of `-u`, else that of this session.

## Program

A list, with **new** "The colors, the panel, the help and the version." as its sentence beside the panel:

- **new** "Colors: dark" or "Colors: light": Enter changes them, as `c`.
- **new** "Panel: shown" or "Panel: hidden": Enter changes it, as Tab. Not shown when reached from Connect, which has no panel.
- **new** "Help": as `?`.
- **new** "Version: airos-tui {version}".

## Disconnecting and leaving

- Esc in the panel asks **new** "Disconnect from {name}?", with **new** "Disconnect" and **new** "Stay", the focus on "Stay".
- Disconnecting shows **new** "Disconnecting…" until the session ends. Then the connection list, with this antenna first among the recent devices (the maintainer, 2026-12-20; today "Exit" ends the program).
- Esc in the connection list leaves the program, as today's "Exit"; ← does nothing there. Ctrl+C leaves it from any screen, as today; it asks first only with changes, which E03 has none of.

## Lists in a narrow window

The pictures are 98 columns wide. Below that, each list keeps its rows on one line, by the system's rule, in this order. The help line shows the row with the focus whole.

| List | First goes | Then |
|---|---|---|
| Stations | The IP, where the names would have fewer than 16 columns (the maintainer, 2026-12-29) | The name is cut with `…` |
| Site survey | The encryption, then the mode, where the SSIDs would have fewer than 16 columns | The SSID is cut with `…` |
| Found devices, Device Discovery | The airOS version, then the mode | The name is cut with `…` |
| Ping, traceroute | — | The host is cut with `…`, down to 8 columns; then the row goes on in the next line |

## State patterns

The system's [State Patterns](../../../ux-system-rust-port/EXPERIENCE.md#state-patterns) hold. What each screen of this epic shows in them:

| Screen | First reading | Empty | No answer | Access refused | Other |
|---|---|---|---|---|---|
| Connect | — | Only "Other ways" | A notice, then the list | The form's reason | No IPv4: `NO_IPV4` in the found group, in place of its reasons |
| Just connected | The panel with `…` | No notices: Status at once | Status or configuration: a notice, then the list | The form's reason | — |
| Status | `…` in each value | — | Muted data, seconds since | [The password box](#asked-again-for-the-password); Esc: muted, "Access denied" | No link; several links |
| Stations | Today's progress | Today's sentences | A notice; the last list stays, else the section's sentence | The password box; Esc: a notice | — |
| Graphs | Blank sparklines, `0` values, as today | Without a station, only the group of this device | Muted data, seconds since | As Status | — |
| Alignment | `…` in place of each figure | No link: today's sentence | Muted figures, seconds since | As Status | Saturated, chains apart: `!` warnings |
| airView | "Waiting for its first data…" | "Gathering data…" | Muted chart, seconds since | As Status | Off, management radio, not running |
| Site survey, Device Discovery | Their progress | Their empty sentence | A notice; the last list stays, else the list of Tools | As Stations | Stopped by the user: what answered, else as with no answer |
| Ping, traceroute, speed test | Their live text | "No data available." | `Error: …` under the table, as today | As Stations | Stopped by the user: the results so far |

The line of seconds of a live section is **new** "No answer for {seconds} s. Still trying.", from 3 s after the last answer or as soon as a read fails. An answer that is an error says its own text there, until 3 s pass with no other (the maintainer, 2026-12-28). That line goes over the data, and the heading of its muted data adds **new** "{seconds} s ago" (system picture 9).

## Key flows

### UJ-1, step by step on E03's screens

1. The list (system picture 1): "Search for antennas on your network".
2. The group "Found on your network" fills; Enter on one shows its data (E1); "Connect".
3. If only HTTP answers: the warning, once. Then the form "Connect to …" (E3) with the user known: they write the password and press Enter.
4. "Reading…", the notices if any, and Status, live (system picture 2).
5. ← to the panel, down to Alignment, Enter: two big figures. **Climax:** the figure stays green and reads "0 dB below the best" as the dish reaches its peak.
6. Esc; airView; ←→ through its views.
7. Esc in the panel: "Disconnect"; the list, with the antenna first.

Failure: the password is wrong. The form comes back with its reason beside the password, and nothing else was lost.

### Another antenna from Tools

Tools, then Device Discovery: Enter on a device, then "Connect". This computer reaches it, so the session ends, "Connecting to …" starts with the same user, and only the password is asked.

Failure: this computer does not reach it. The notice says so, and the user is still connected to the first antenna.
