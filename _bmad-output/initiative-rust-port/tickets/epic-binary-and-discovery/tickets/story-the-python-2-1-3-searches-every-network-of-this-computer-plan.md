---
title: 'The Python 2.1.3 searches every network of this computer'
type: bugfix
ticket: '13'
created: '2026-12-19'
status: done
baseline_revision: '69782699dbbd4ead36bfc9426413b9f2b616218b'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-the-python-2-1-3-searches-every-network-of-this-computer.md, _bmad-output/initiative-rust-port/research/network-situations.py, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-82, E02-REQ-82.1 to 82.5, E02-REQ-83, E02-REQ-83.1 to 83.7, E02-REQ-84, E02-REQ-84.1, E02-REQ-85, E02-REQ-85.1; INV-3, INV-8, INV-9

**Problem:** The Python 2.1.2 searches only the first network of each interface, blames the antenna when this computer has no IPv4 address, and waits for as long as a web goes on sending its answer.

**Approach:** On a branch from `main`, read every address of each interface, say that there is none when there is none, and give each request of the active search 15 s in all. Then, each with the maintainer's yes, its push and its release as 2.1.3.

## Boundaries & Constraints

**Always:**
- INV-3: tests only in namespaces and on 127.0.0.0/8. INV-8: nothing leaves the user's networks unasked. INV-9: each text in English and Spanish, as the maintainer approved them (the story's Notes).
- The query, the headers, the pace, the exit codes and what 2.1.2 does with one address for each interface stay, the order of the interfaces included. Python 3.10; the standard library only.
- Decision (the maintainer, 2026-12-20): points 1 and 2 of the project's private notes go in 2.1.3 too, as those notes say; point 4 does not. Nothing pushed describes them before 2.1.3 is published.
- Each of the two outward steps (the push to `main`, the release) waits for a yes of its own.

**Never:** the Rust program or anything in `rust/` (story 14, ref 2.14); IPv6; how long the program takes to end after Ctrl+C; edits of `tests/test_neighbors_netns.py`, which `rust-port` has changed.

## I/O & Edge-Case Matrix

All in `tests/test_networks_netns.py` (new), but for the last two rows.

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E02-REQ-82, 82.2 | Two networks | `10.0.0.5/30` and `192.168.1.2/29` on `v0`, `--active-scan` | 6 addresses asked: one and five | None |
| E02-REQ-82.1 | The same, heard at the link's other end | `--discover` | As many queries from each address | None |
| E02-REQ-82.1, 82.2 | Two addresses of one network | `192.168.1.3/29` besides | Queries from the first one only; neither is asked for its web | None |
| E02-REQ-82.1 | Two interfaces on one network | `192.168.1.4/29` on `w0` | Queries through each | None |
| E02-REQ-82.3 | One network | `--target 192.168.1.0/29`; its broadcast | Queries from 192.168.1.2 only | None |
| E02-REQ-82.4 | A label | `192.168.1.2` as `v0:x` | The antenna's interface is `v0` | None |
| E02-REQ-82.5 | Left out | A second network of a /16; one of a /32 | The note on the first; neither asked | None |
| E02-REQ-83, 83.1, 83.3 | No address, a CDP announcement | Table and `--json`, `en` and `es` | The text on standard error; the antenna listed | Exit 0 |
| E02-REQ-83, 83.1, 83.6 | No address, nobody | `--active-scan` | The text; none of the three causes; no "0 addresses" | Exit 1 |
| E02-REQ-83.2 | The same on the screen | The list; its active search | The text in both; nothing asked | None |
| E02-REQ-83.4 | Loopback | `--target 127.0.0.1`; `localhost` | The simulator's antenna, without the text | None |
| E02-REQ-83.5 | Addresses that cannot be read | `socket.if_nameindex` fails | 2.1.2's search and hints, without the text | None |
| E02-REQ-83.7 | Bad target, no address | `10.0.0.0/8`; a text that is no address | 2.1.2's error alone | Exit 2 |
| E02-REQ-84, 84.1 | Webs that never end: in the body, in a header, over TLS | Beside an antenna | It is listed; the search ends after its second round; `debug.log` has a `TimeoutError` at 15 s for each | Asked again, then given up |
| E02-REQ-84 | A slow web | Whole after 7 s, over HTTP and HTTPS | Found | None |
| Decision | Private notes, points 1 and 2 | As each point says | As each point says, in `tests/test_discovery.py` | None |
| E02-REQ-85, 85.1 | Release | PyPI, GitHub, `docs/design.md` | 2.1.3 there and the latest; the three situations | By hand: no test sees a publication |

</frozen-after-approval>

## Code Map

Lines of `main` at `6978269`, read on 2026-12-19.

- `airos_tui/device/discovery.py:131` `local_ipv4` -- one address for each interface (SIOCGIFADDR by its name); `[]` also when it cannot read them. Used by `target_problem`, `discover`, `active_scan`, `cli.py:44` and `screens/discovery.py:88`
- `:267` `discover` -- its `send` goes once through each entry of `per_iface`, from that entry's address (IP_PKTINFO). `_local_for`, `probe_plan` and `query_plan` (`:182` to `:217`) choose the entries, and take several for one interface as they are
- `:749` `scan_ranges`, `:977` `scan_addresses` -- already count each network and address once, and leave out every address in `ifaces`: nothing to change
- `:824` `_get` -- `READ_SECONDS` (8 s) is for each read. The TLS handshake needs nothing: its 8 s are for all of it (run on 3.10.22 and 3.15.3 against one that comes byte by byte)
- `airos_tui/cli.py:34` `cli_discover`; `airos_tui/screens/discovery.py:14` `NOBODY_HINT`, `:64` `_active_screen`, `:109` `discovery_screen` -- where the causes are said
- `airos_tui/device/network.py:351` `_network` -- reuse
- `tests/_common.py` `FakeUI`, `suite`, `check`; `tests/test_neighbors_netns.py` -- how a suite starts again inside its namespace, and its CDP sender

## Tasks & Acceptance

**Execution:**
- [x] a git worktree outside the repository, branch `python-2.1.3` from `origin/main` -- `rust-port`'s tree stays as it is
- [x] `airos_tui/device/discovery.py` -- every address of each interface; whether there is none, apart from "cannot be read"; one query for each network of each interface; `ANSWER_SECONDS = 15.0` in `_get`
- [x] `airos_tui/screens/discovery.py`, `airos_tui/cli.py`, `airos_tui/locales/es.json` -- the text, in the place of the causes
- [x] `tests/test_networks_netns.py`, `tests/run.py` -- the matrix, as a suite of its own
- [x] `airos_tui/device/discovery.py`, `airos_tui/core/debuglog.py`, `tests/test_discovery.py` -- points 1 and 2 of `.wiki/pages/seguridad/puntos-de-la-retro-e02.md` (out of git)
- [x] `docs/design.md`, section Discovery -- the three situations
- [x] `airos_tui/__init__.py` -- 2.1.3, in a commit of its own, as 2.1.2's was
- [x] push, its CI, the release `v2.1.3`, PyPI -- each outward step after the maintainer's yes, the release right after the push's CI
- [x] once it is published: a note on story 14 with the two points, the units they touch and `docs/design.md`'s sentence on them, and this plan's commit on `rust-port`

**Acceptance Criteria:**
- E02-REQ-82: WHILE each interface has one address, `--discover` and the active search shall send and say what 2.1.2 does.
- E02-REQ-84: WHEN a request is given up, the search shall have no thread left that waits for it.
- INV-9: `tests/test_i18n.py` shall pass with the new text in both languages.

## Implementation Notes

Where and how to work (2026-12-20):

- The program is in the worktree `/var/tmp/airos-tui-2.1.3`, branch `python-2.1.3`: every path of the Code Map and of the tasks is from there. `/home/kali/src/airos-tui` is `rust-port`: read it only. The context files and the private notes (`/home/kali/src/airos-tui/.wiki/pages/seguridad/puntos-de-la-retro-e02.md`) are there.
- No commit, no push: the tree stays uncommitted for the review. The version, the push and what follows are the orchestrator's.
- The computer is on battery: no full battery of tests and no e2e. The narrow run is `AIROS_TEST_WORK=/tmp/opencode/story2-13/work python3 -u tests/run.py test_discovery test_neighbors test_neighbors_netns test_networks_netns test_i18n` (178 OK in 46 s on 2.1.2, without the new suite), one at a time. Python 3.10 is `/home/kali/.local/bin/python3.10`.
- The scripts of the investigation are in `/tmp/opencode/story2-13`, to read and not to keep: `addresses.py` (the two ioctls, and what each query leaves from), `slow.py` (webs that never end, and slow ones), `log.py`, and `proto/` (the 15 s). 2.1.2 is in `main/`.
- A test of today that fixes what the matrix changes may change with it, and the report says which and why. No other expected value changes.

From the build (2026-12-20):

- On 2.1.2's program the new suite fails in the three situations (8 of its 35 checks pass there). No expected value of the suites of before changed.
- The orchestrator closed one gap before the review: a lone address whose label is not its interface's name was taken for none. It now counts as "cannot be read", which searches as 2.1.2 did with it. Seen with `ip addr add ... label other` in a namespace.
- E02-REQ-82's acceptance criterion, run by the orchestrator on the final reading of the addresses: 2.1.2 and this tree, each in a namespace of its own with one address for each of four interfaces (a /29, a /30, a /16 and a /32), in 36 command lines: the same outputs, exit codes, datagrams, addresses asked by ARP and web requests. The same list of addresses too with 24 interfaces made in no order, some down and some renamed. It is no test of the repository, as that has no 2.1.2 to run; the suites of before, with no expected value changed, are what stays.
- The five suites of the narrow run: 220 OK, 0 FAIL, on 3.15.3 and on 3.10.22.
- Accepted: one IP with two netmasks on one interface gives the first netmask twice, as SIOCGIFNETMASK finds an address by its label and its IP. 2.1.2 saw that first one only.
- With no address the screen does not wait its 3 s of search: there is nobody to ask.

After the review's patch (2026-12-20):

- With 2.1.2's `query_plan` planted, the two new cases of overlapping networks fail. The narrow run: 222 OK, 0 FAIL, on 3.10.22.
- The whole battery with `--e2e`, once, on the final tree, on battery with the maintainer's leave for this one time: 2293 OK, 0 FAIL, nothing skipped, the three emulated firmwares included.
- Commits of `python-2.1.3`, on `6978269`: `8abc98f`, the change, and `d18346a`, the version.

On GitHub and PyPI (2026-12-20), each step with the maintainer's yes:

- The push of `d18346a` to `main`: CI run 50578766736, green on Python 3.10 and on the latest, 2137 OK and 0 FAIL on each, the new suite's 37 checks included.
- The release `v2.1.3` on that commit, GitHub's latest, and the publishing run 50579221661 (E02-REQ-85). `pip download airos-tui==2.1.3` gives it, and its wheel has the same 64 files as the one built here from that commit.

## Plan Change Log

## Review Triage Log

**Pass 1, quick (2026-12-20):** high 0, medium 1, low 4, false 0, maybe-false 0.

| # | Finding | Verdict | Route | Evidence |
| --- | --- | --- | --- | --- |
| 1 | An address whose label is not its interface's name is left out when another one can be read (E02-REQ-82) | low | rejected | Run in a namespace: with `10.0.0.5/30` and `192.168.1.2/29 label other` on `v0`, only the first is listed. 2.1.2 left it out too. A label is `name` or `name:x` in what sets them, and the kernel renames them with the interface; one of another form is written by hand. Its interface is not in what the ioctl gives, so the fix is another way of reading the addresses |
| 2 | With overlapping networks on one interface, the target's queries leave from an address outside it too (E02-REQ-82.3) | medium | patch | Run: `query_plan("192.168.1.0/24")` with a /16 and that /24 on one interface returns both entries. With each on its own interface, 2.1.2 asks through both, and that stays |
| 3 | After an active search, the screen's list gives the usual causes, though discovery was never sent | low | rejected | Only if the address arrives with the list on the screen, the next thing is the active search, and it finds nobody. The computer has an address by then, so E02-REQ-83.1 holds, and the first option of that list is to search again. The other way, the list would say that there is no address when there is one |
| 4 | Comments and names of tests tell of the private points | low | rejected | They say what the code does, which the code shows by itself; none says what was wrong or what could be done with it. The commits' messages do not either. The release goes right after the push's CI |
| 5 | `docs/design.md` does not tell all that `_plain` changes | low | after the release | The sentence goes with story 14's change of that document |

## Design Notes

- **Addresses:** SIOCGIFCONF gives every address with its label, and SIOCGIFNETMASK the netmask of each when it is given that same entry. Run in a namespace on 3.10.22 and 3.15.3: labels, secondary addresses and 66 addresses, with a buffer that grows. The name is the label up to its `:`. The entries go in the order of `if_nameindex()`, as 2.1.2's, and by the kernel's order inside each interface.
- **Every address stays in the list**, and repeated networks go only when sending: the active search must not ask this computer's other address.
- **When the text is said:** after the target is accepted and before searching, so that nobody waits 65 s to read it. At the end, "No airOS antenna answered" stays, without the hints. A target resolves to 127.0.0.0/8 or not only when there is no address.
- **15 s:** `http.client` reads through the connection's `makefile()`. An object in its place gives each read the smaller of 8 s and what is left. Its `close()` does nothing, as `http.client` closes it before the body is read; `_get` closes the socket. A prototype, on both Pythons, ended by itself in 32 s beside three webs that never end, with the four antennas found.
- **A suite of its own:** `rust-port` changed `test_neighbors_netns.py` by 301 lines, and story 14 brings this branch there.

## Verification

**Commands:**
- `python3 tests/test_networks_netns.py`, with `python3` and with `python3.10` -- expected: `FAILURES: none`
- The same suite on 2.1.2's `airos_tui` -- expected: it fails in each of the three situations
- `python3 -u tests/run.py --e2e`, once at the end -- expected: 0 FAIL
- `pip download --no-deps airos-tui==2.1.3`; `gh release view` -- expected: there; `v2.1.3`
