---
type: epic
title: "Writing with test mode"
parent: initiative-rust-port
covers: [E04, CAP-6, CAP-7]
okrs: []
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: []
after: []
refined: false
risk: high
---

# Writing with test mode

## Description

Pending changes, safe writes (the configuration read again before writing), Test mode with keep, revert and time-out, following the antenna by its MAC when its address, port or protocol moves, the local backup, searching and editing any configuration key, and the quick settings: name, SSID, WPA2 key and power ([PRD, E04](../../prd-rust-port/prd-rust-port.md#e04-writing-with-test-mode)). It ports no unit: its flows live in `airos-tui-flows`, on top of units already gated (AD-11; [spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)). Following the antenna covers every case of the Python's follow plan (`airos_tui/screens/network.py:164-240`): a new address, the DHCP or PPPoE fallback, a change of network mode and an uploaded backup, which E06 and E08 then reuse.

## Outcome

The maintainer applies a change to an antenna in service without being locked out (UJ-2), starting with the quick settings.

## OKRs

No key result of O1 moves here; INV-1 and the counter-metric "Nothing left out" check this epic. `bench.py` still measures Start, Memory, Live CPU and Size on its 0.x.

## Invariants

Every epic inherits the initiative's invariants ([initiative](../../initiative-rust-port.md#invariants)).

- **INV-1 — Same behavior toward the antenna:** The Rust version shall send each antenna the requests, keys and values the Python version sends, on airOS 8 and on airOS 6 over HTTP.
- **INV-2 — Done at the gate:** IF `rust-anything gate` has not passed on a unit, THEN the builder shall not mark that unit done.
- **INV-3 — No traffic to real devices:** IF the maintainer has not authorized it for the current task, THEN the agent shall not send traffic to a real device or network.
- **INV-4 — No secrets in files:**
  - Contributors and agents shall keep passwords, keys and other secrets out of the code, fixtures, documents and logs.
  - The Rust version shall create its backups, `debug.log` and `recent.json` readable only by their user.
- **INV-5 — Same data folder:** The Rust version shall read and write the files of `~/.local/share/airos-tui/` (or `$XDG_DATA_HOME/airos-tui/`) in the Python version's formats.
- **INV-6 — Nothing else to install:** The `airos-tui` executable shall run with no Python interpreter, `dialog` or `whiptail` on the host.
- **INV-7 — What the compiler checks:**
  - The released Rust code shall contain no `unsafe`.
  - The released Rust code shall pass `cargo clippy -- -D warnings`.
- **INV-8 — Nothing leaves the user's networks unasked:** IF the user has not asked for a firmware check, download or release notes, THEN the Rust version shall send nothing beyond the user's networks.
- **INV-9 — Two languages:** The Rust version shall show every user-facing text in the language the user chose, English or Spanish.

## Done when

- UJ-2 runs against the simulator with a quick setting, through keep, revert and a timed-out test, as a tmux scenario and as a flow test with a scripted `Prompt`.
- After a test moves the antenna's address, port or protocol, the program finds the same antenna by its MAC and points at where it answers.
- The journals of those runs by the Python and by the Rust airos-tui against the Rust simulator match (AD-12, INV-1).
- Searching and editing any configuration key, and each quick setting, run against the simulator with matching journals.
- Kicking one station or all of them and, on a station, reconnecting to its access point run against the simulator with matching journals.
- A panic during a user action keeps Pending changes (AD-18).
- The local backup is written in the Python's format with mode 0600 (INV-4, INV-5).
- Its 0.x pre-release is on GitHub, with `bench.py` run on it.

## Boundaries

- Non-goal: the Wireless section beyond the quick settings (E05), and the Network, Services and System pages (E06, E07).
- Non-goal: the antenna's own backups and loading them (E08).
- Touch point: `core-validation`, `device-network`, `device-limits` and `device-discovery` (owner: epic-binary-and-discovery), and `device-wireless`, `device-system`, `device-netmode`, `device-services` and `device-status` (owner: epic-read-only-connection) — consumed.
- Touch point: the Session, the `Prompt` trait, the widgets and the terminal's panic recovery — consumed; owner: epic-read-only-connection.
- Touch point: Pending changes, safe write, Test mode and following the antenna — consumed by E05 to E08.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections Capabilities, Invariants, Notes (Source conflict)
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, sections Epic map E04, Journeys (UJ-2), Shared nouns and seams (Pending changes, Test mode)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Contract index, Explicitly deferred decisions (AD-11, AD-12, AD-18)
- design — docs/design.md, section Test mode and safe writes

## Notes

- Decision: 2026-12-20 (the maintainer) — This epic owns kicking stations and reconnecting to the access point (`_kick`, `airos_tui/screens/stations.py`; `kick_station`, `airos_tui/device/client.py`). No ticket had them, and E03, which builds the Stations screen, only reads. They are sent at once: they are not Pending changes and need no Test mode.
- Decision: 2026-12-20 (the maintainer) — While a test waits for an answer, its box reads the status every second, where the Python reads it once. It goes in `docs/design.md`, with the change that brings it.
- From the UX system: "Changes" lists settings by their name, not keys. This epic defines the map from keys to names, and each settings epic fills its part ([Changes](../../ux-system-rust-port/EXPERIENCE.md#changes)).
- Decision: 2026-12-13 — This epic owns the whole follow plan (address, DHCP or PPPoE fallback, network mode, uploaded backup): the apply flow is its first user (`apply.py:283`), and E06 and E08 reuse it (`system.py:900`), so E08 needs no E06.
- Open question: Pending changes and Test mode in flows (Contract index). Owner: E04's `arch-epic`; before the first flow.
- Open question: OQ-6, its second half — what the program does when a change it applies would leave an airOS 6 answering only over HTTPS. Owner: E04's `arch-epic`.
- Open question: The apply review warns that the radio turns off through `radio_on` of `device-radio`, which the spine ports in E05 (the Source conflict in the initiative's Notes). Owner: the maintainer; before the first flow.
- From E02: the body of an upload (`_multipart`, `airos_tui/device/client.py`) is not ported. The write on airOS 6 is its first user, as it uploads the whole configuration; E08 uploads backups and firmware with it.
- From E02: C12, the comparison of the journals, leaves to this epic's design what the program dates. On airOS 8 the write puts the time in its body (`system.cfg.editor.webui`, inside `cfgData`), so two journals of one write differ each second, in `form` and in `body_sha256`. The name of a backup has its time too.
