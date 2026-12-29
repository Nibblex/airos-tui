<!-- bmad:context -->
<!-- Verified 2026-12-12 against 16085d4. Managed by bmad-project-context; edits inside this block are replaced on refresh. Keep anything you want preserved outside the markers. -->

## airos-tui

Terminal UI that configures Ubiquiti airMAX antennas (airOS 8 and airOS 6) over HTTP/HTTPS the way each device's own web does. Python 3.10+, standard library only, with `dialog` or `whiptail` on screen; `airos_simulator/` fakes both firmwares for the tests. How each part mirrors the web: `docs/design.md`. On the `rust-port` branch it is being rewritten in Rust with rust-anything, planned with BMad in `_bmad-output/`.

## Policy

- Do what each device's web does: same requests, keys, values, validations and steps. Deviate only where the web's behavior is dangerous or broken, and document the deviation in the code and in `docs/design.md`.
- Never send traffic to a real device or network without the maintainer's explicit authorization for that task; test against `airos_simulator/` on 127.0.0.x or in an isolated network namespace.
- Never write passwords, keys or other secrets into files (code, fixtures, docs, logs); the program asks for them or reads `AIROS_PASSWORD`. Anonymize data captured from a real device before adding it to `tests/fixtures/`.
- Add no third-party Python dependency; use the standard library.
- Rust port: a unit is done only when `rust-anything gate` passes on it, never on "it compiles" or on its own tests alone.

## Where things are

- Layers: `airos_tui/core/` → `device/` (HTTP client and each web page as a model, no UI) → `screens/` (dialog and menus) → `cli.py`. Never import from a later layer.
- Releases of the Python program: bump `__version__` in `airos_tui/core/version.py`, then publish a GitHub release tagged `v<version>`; `.github/workflows/publish.yml` uploads it to PyPI and refuses a tag that does not match.
- Releases of the Rust programs (0.x, on `rust-port`): bump `version` in `rust/airos-tui/Cargo.toml` and its entry of `rust/Cargo.lock`, and the version in `rust/release-notes.md` and README.md's install lines; then the maintainer's tag `rust-v<version>` has `.github/workflows/release-rust.yml` build, prove and draft it. Never release a binary built by hand. How to measure and publish the draft: `docs/design.md`, The releases of the Rust programs.

## Running and verifying

- CI (`.github/workflows/tests.yml`) runs the suites on Python 3.10 and the latest and, on the `rust-port` branch, the suites and the e2e scenarios against the Rust simulator (`AIROS_SIM=rust`): run single suites while iterating (`python3 tests/test_<name>.py`) and the full battery `python3 -u tests/run.py --e2e` (about 7 minutes; needs tmux and dialog) once at the end of each batch of changes.
- After a change in `airos_simulator/` or `rust/`, run also what CI's `rust` job runs and the battery does not: `cargo test --workspace --locked` in `rust/`, `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check` and `python3 tests/compare_sims.py` (these two need Python 3.15).
- After a change in the Rust `airos-tui` or in what it is built from, or in the Python's `--discover`, build it (`cargo build -p airos-tui --locked` in `rust/`) and run `tests/test_neighbors_netns.py` and `tests/test_networks_netns.py` with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui python3`, `python3 tests/compare_programs.py` (what both print), `python3 tests/compare_journals.py` (what both send, in searches and through their screens; about 2 minutes; needs tmux and dialog) and `python3 tests/compare_random.py` (both, on random webs, datagrams and command lines; about 3 minutes), as CI's `rust` job does. The five run in network namespaces; never run `--discover` with no target, or with one outside 127.0.0.0/8, out of them.
- A push to `rust-port` that changes anything in `rust/` but its `.md` files, `.github/workflows/release-rust.yml` or `tests/check_release.py` runs the release's build and checks, without the draft: look at that run too.
- Build, compare and gate a unit of `rust/units/` through `sh rust/unit.sh UNIT build diff gate`, never with `rust-anything` directly: it gives each unit a target folder of its own, as one unit's build can break another's in a shared one.
- Do not edit the working tree while a battery runs: its suites and e2e scenarios import and launch it mid-run, and fail spuriously.
- Run one battery at a time: two share ports, `/tmp/airos-tui-tests` and tmux, and one fails for the other.
- `test_emu6`, `test_emu6_pages` and `test_emu8` skip themselves and pass when QEMU or their firmware is missing: the total counts them apart, and their lines say what is missing.
- New suite: add it to `SUITES` in `tests/run.py` and give it 127.0.0.x ports no other suite uses; suites run in parallel and a shared port fails both.
- `rust-anything analyze` mixes in BMad's own scripts: run it with `--exclude '_bmad/**' --exclude '.agents/**' --exclude 'tests/**'`.

## Conventions that differ from defaults

- Write code, docstrings, comments, tests and planning documents in English, even when the conversation is in Spanish.
- Route every user-facing string through `tr()` or `N_()` and add its Spanish text to `airos_tui/locales/es.json`; `tests/test_i18n.py` fails on a missing or unused entry. Rewrite that file with `json.dumps(..., indent=1, ensure_ascii=False)` plus a final newline, or the diff touches every line.
- Keep the Rust's catalog, `rust/crates/airos-tui-catalog/locales/es.json`, with every entry of the Python's: `rust/airos-tui/tests/catalog.rs` fails if one is missing or differs. A text that only the Rust uses goes only there.
- Order package imports by layer (core, device, screens), not alphabetically; isort is off on purpose (`ruff.toml`).
- Tests are plain scripts using `check()` from `tests/_common.py`, not pytest.
- In Rust comments, name the Python function that the code mirrors, not its line number: the lines move.

## Known pitfalls

- Keep the code working on Python 3.10, the oldest `pyproject.toml` allows, even though newer ones are what agents run locally: `socket.IP_PKTINFO` only exists from 3.12 (use `discovery.IP_PKTINFO`), and on 3.10 a `Thread.join()` interrupted by Ctrl+C marks a running thread as finished (wait on an `Event` instead).
- In tests, compare against the full catalog message: `tr()` of a fragment of it is not in `es.json` and stays in English.

<!-- /bmad:context -->
