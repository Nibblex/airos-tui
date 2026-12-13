# Rust migration plan: airos-tui (Python)

> **How this report was made** (note added by hand, 2026-12-13; the rest is the tool's output as printed): `rust-anything analyze --whole-app --exclude '_bmad/**' --exclude '.agents/**' --exclude 'tests/**' -o <this file>`, with rust-anything 5.3.1 as released (without AD-21's patches), on the tree of `rust-port`'s `57a57d3`, right after AD-7's move (E01, story 1). The tool's "Left out" line names only the `_bmad/` files, and it counts test files even under `tests/**` (the 38th is `tests/bench/bench.py`, added after the first report). The same command before the move gave the 3 units of [rust-anything-analyze.md](rust-anything-analyze.md), with `airos_tui/`, `device/` and `screens/` in one tangled piece.
>
> **What the spine overrides here:** units are the modules of `core/` and `device/`, one each, not folders; `screens/`, `cli.py`, `core/errors.py` and `core/version.py` are not units (AD-1), so "Start here" and the waves give the import order only. The shape is not a server: airos-tui is an interactive TUI and the simulator the one server, with no front door (AD-6), so D1's axum answer does not apply.

1 package, 59 source files (19713 lines), 38 test files, 0 UI files, grouped into 5 units.

> Planned: everything. Left out: files `--exclude` matches: 14 files (`_bmad/method/scripts/`, `_bmad/scripts/`). `--package`, `--include` and `--exclude` choose what is planned.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 1 | 4 | 0 | 0 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `airos_tui/` | 655 | 59 | 61 | 1 | PyO3 | String offsets and slicing (3); Dynamic typing (17); Generators (2) |
| 2 | `airos_tui/core/` | 570 | 39 | 10 | 1 | PyO3 | Regexes built at runtime (9); Regex features the `regex` crate lacks (7); Hash iteration order (5) |
| 3 | `airos_tui/device/` | 8187 | 32 | 0 | 2 | PyO3 | Hash iteration order (81); String offsets and slicing (73); Regex features the `regex` crate lacks (30) |
| 4 | `airos_simulator/` | 2223 | 30 | 0 | 1 | PyO3 | Regex features the `regex` crate lacks (14); String offsets and slicing (12); Hash iteration order (3) |
| 5 | `airos_tui/screens/` | 8078 | 27 | 0 | 2 | PyO3 | String offsets and slicing (48); Hash iteration order (38); Regex features the `regex` crate lacks (4) |

### `airos_tui/`

655 lines in 3 files, wave 3, priority 59, readiness 61, bridge **PyO3**.

- Imports `airos_tui/core/`, `airos_tui/device/`, `airos_tui/screens/`: port them first, or port them together.
- 1 test file imports it directly.
- String offsets and slicing x3: `airos_tui/cli.py:358`, `airos_tui/cli.py:384`, `airos_tui/cli.py:592`
- Dynamic typing x17: `airos_tui/cli.py:34`, `airos_tui/cli.py:40`, `airos_tui/cli.py:41`
- Generators x2: `airos_tui/cli.py:562`
- State outside the arguments (globals, environment) x2: `airos_tui/__main__.py:6`, `airos_tui/cli.py:459`
- Concurrency x1: `airos_tui/cli.py:94`
- Exceptions x23: `airos_tui/cli.py:43`, `airos_tui/cli.py:58`, `airos_tui/cli.py:90`
- Number semantics x11: `airos_tui/cli.py:162`, `airos_tui/cli.py:183`, `airos_tui/cli.py:205`
- Clock and random numbers x2: `airos_tui/cli.py:442`, `airos_tui/cli.py:450`

### `airos_tui/core/`

570 lines in 7 files, wave 0, priority 39, readiness 10, bridge **PyO3**.

- Leaf: imports no other unit.
- 1 test file imports it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- Regexes built at runtime x9: `airos_tui/core/config.py:11`, `airos_tui/core/config.py:32`, `airos_tui/core/config.py:42`
- Regex features the `regex` crate lacks x7: `airos_tui/core/config.py:37`, `airos_tui/core/config.py:48`, `airos_tui/core/config.py:258`
- Hash iteration order x5: `airos_tui/core/config.py:82`, `airos_tui/core/config.py:114`, `airos_tui/core/config.py:150`
- String offsets and slicing x2: `airos_tui/core/debuglog.py:64`, `airos_tui/core/debuglog.py:85`
- Dynamic typing x15: `airos_tui/core/config.py:101`, `airos_tui/core/config.py:127`, `airos_tui/core/config.py:134`
- State outside the arguments (globals, environment) x11: `airos_tui/core/config.py:27`, `airos_tui/core/debuglog.py:91`, `airos_tui/core/debuglog.py:105`
- Class inheritance x6: `airos_tui/core/errors.py:5`, `airos_tui/core/errors.py:9`, `airos_tui/core/errors.py:17`
- Division and modulo x6: `airos_tui/core/config.py:140`, `airos_tui/core/debuglog.py:125`, `airos_tui/core/debuglog.py:149`
- Integer width and overflow x2: `airos_tui/core/config.py:249`, `airos_tui/core/config.py:250`
- Number semantics x27: `airos_tui/core/config.py:66`, `airos_tui/core/config.py:107`, `airos_tui/core/config.py:111`
- Exceptions x8: `airos_tui/core/config.py:20`, `airos_tui/core/config.py:128`, `airos_tui/core/config.py:203`
- Clock and random numbers x3: `airos_tui/core/debuglog.py:99`, `airos_tui/core/debuglog.py:149`

### `airos_tui/device/`

8187 lines in 20 files, wave 1, priority 32, readiness 0, bridge **PyO3**.

- Imports `airos_tui/core/`: port it first, or port them together.
- 2 test files import it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- Hash iteration order x81: `airos_tui/device/advnet.py:32`, `airos_tui/device/advnet.py:33`, `airos_tui/device/advnet.py:35`
- String offsets and slicing x73: `airos_tui/device/advnet.py:141`, `airos_tui/device/airview.py:155`, `airos_tui/device/airview.py:160`
- Regex features the `regex` crate lacks x30: `airos_tui/device/advnet.py:251`, `airos_tui/device/client.py:69`, `airos_tui/device/client.py:79`
- Regexes built at runtime x12: `airos_tui/device/client.py:471`, `airos_tui/device/firewall.py:73`, `airos_tui/device/firewall.py:139`
- Dynamic typing x204: `airos_tui/device/advnet.py:105`, `airos_tui/device/advnet.py:220`, `airos_tui/device/airview.py:50`
- Division and modulo x31: `airos_tui/device/airview.py:166`, `airos_tui/device/airview.py:247`, `airos_tui/device/airview.py:290`
- Integer width and overflow x9: `airos_tui/device/airview.py:228`, `airos_tui/device/dhcp.py:47`, `airos_tui/device/dhcp.py:51`
- Class inheritance x1: `airos_tui/device/limits.py:42`
- Number semantics x225: `airos_tui/device/advnet.py:33`, `airos_tui/device/advnet.py:35`, `airos_tui/device/advnet.py:66`
- Exceptions x172: `airos_tui/device/airview.py:397`, `airos_tui/device/airview.py:459`, `airos_tui/device/airview.py:464`
- Clock and random numbers x25: `airos_tui/device/airview.py:354`, `airos_tui/device/airview.py:355`, `airos_tui/device/airview.py:356`

### `airos_simulator/`

2223 lines in 11 files, wave 0, priority 30, readiness 0, bridge **PyO3**.

- Leaf: imports no other unit.
- 1 test file imports it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- Regex features the `regex` crate lacks x14: `airos_simulator/data.py:16`, `airos_simulator/device.py:25`, `airos_simulator/device.py:185`
- String offsets and slicing x12: `airos_simulator/cfgfile.py:27`, `airos_simulator/cli.py:14`, `airos_simulator/device.py:227`
- Hash iteration order x3: `airos_simulator/device.py:563`, `airos_simulator/device.py:574`, `airos_simulator/device.py:670`
- Regexes built at runtime x2: `airos_simulator/device.py:552`, `airos_simulator/device.py:575`
- Dynamic typing x16: `airos_simulator/cli.py:12`, `airos_simulator/data.py:294`, `airos_simulator/data.py:298`
- Division and modulo x15: `airos_simulator/data.py:319`, `airos_simulator/data.py:333`, `airos_simulator/data.py:384`
- State outside the arguments (globals, environment) x7: `airos_simulator/__main__.py:8`, `airos_simulator/i18n.py:12`, `airos_simulator/i18n.py:26`
- Concurrency x3: `airos_simulator/server.py:115`, `airos_simulator/server.py:138`, `airos_simulator/server.py:163`
- Class inheritance x2: `airos_simulator/server.py:21`, `airos_simulator/server.py:143`
- Integer width and overflow x1: `airos_simulator/frames.py:42`
- Clock and random numbers x49: `airos_simulator/data.py:383`, `airos_simulator/device.py:84`, `airos_simulator/device.py:100`
- Number semantics x30: `airos_simulator/cli.py:12`, `airos_simulator/data.py:317`, `airos_simulator/data.py:332`
- Exceptions x10: `airos_simulator/cli.py:31`, `airos_simulator/cli.py:103`, `airos_simulator/cli.py:108`

### `airos_tui/screens/`

8078 lines in 18 files, wave 2, priority 27, readiness 0, bridge **PyO3**.

- Imports `airos_tui/core/`, `airos_tui/device/`: port them first, or port them together.
- 2 test files import it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- String offsets and slicing x48: `airos_tui/screens/app.py:95`, `airos_tui/screens/app.py:456`, `airos_tui/screens/app.py:506`
- Hash iteration order x38: `airos_tui/screens/app.py:63`, `airos_tui/screens/app.py:91`, `airos_tui/screens/app.py:93`
- Regex features the `regex` crate lacks x4: `airos_tui/screens/firmware.py:35`, `airos_tui/screens/firmware.py:36`, `airos_tui/screens/services.py:39`
- Dynamic typing x82: `airos_tui/screens/app.py:119`, `airos_tui/screens/app.py:221`, `airos_tui/screens/app.py:240`
- State outside the arguments (globals, environment) x12: `airos_tui/screens/app.py:236`, `airos_tui/screens/firmware.py:292`, `airos_tui/screens/firmware.py:297`
- Division and modulo x7: `airos_tui/screens/discovery.py:95`, `airos_tui/screens/system.py:365`, `airos_tui/screens/ui.py:158`
- Concurrency x3: `airos_tui/screens/firmware.py:236`, `airos_tui/screens/nettools.py:268`, `airos_tui/screens/ui.py:593`
- Class inheritance x1: `airos_tui/screens/app.py:40`
- Number semantics x116: `airos_tui/screens/app.py:46`, `airos_tui/screens/app.py:54`, `airos_tui/screens/app.py:56`
- Exceptions x106: `airos_tui/screens/airview.py:31`, `airos_tui/screens/app.py:79`, `airos_tui/screens/app.py:223`
- Clock and random numbers x29: `airos_tui/screens/airview.py:58`, `airos_tui/screens/apply.py:70`, `airos_tui/screens/apply.py:73`

## Why these picks, and what is left to decide

- `airos_tui/`: Pick 1 of 5: priority 59, readiness 61, 655 lines, status ready.
  - 6 of 12 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `airos_tui/cli.py:358`, `airos_tui/cli.py:384`, `airos_tui/cli.py:592`.
- `airos_tui/core/`: Pick 2 of 5: priority 39, readiness 10, 570 lines, status caution.
  - Status caution: read its risks before you pick it.
  - 14 of 31 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `airos_tui/core/config.py:11`, `airos_tui/core/config.py:32`, `airos_tui/core/config.py:42`, `airos_tui/core/config.py:37`, `airos_tui/core/config.py:48`.
- `airos_tui/device/`: Pick 3 of 5: priority 32, readiness 0, 8187 lines, status caution.
  - Within 2 priority points of `airos_simulator/`: the scores do not tell them apart. Ask which the user needs first.
  - Status caution: read its risks before you pick it.
  - 9 of 322 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `airos_tui/device/advnet.py:32`, `airos_tui/device/advnet.py:33`, `airos_tui/device/advnet.py:35`, `airos_tui/device/advnet.py:141`, `airos_tui/device/airview.py:155`.
- `airos_simulator/`: Pick 4 of 5: priority 30, readiness 0, 2223 lines, status caution.
  - Status caution: read its risks before you pick it.
  - 8 of 24 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `airos_simulator/data.py:16`, `airos_simulator/device.py:25`, `airos_simulator/device.py:185`, `airos_simulator/cfgfile.py:27`, `airos_simulator/cli.py:14`.
- `airos_tui/screens/`: Pick 5 of 5: priority 27, readiness 0, 8078 lines, status caution.
  - Status caution: read its risks before you pick it.
  - 12 of 26 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `airos_tui/screens/app.py:95`, `airos_tui/screens/app.py:456`, `airos_tui/screens/app.py:506`, `airos_tui/screens/app.py:63`, `airos_tui/screens/app.py:91`.

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. airos-tui (`.`, portable, 38 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `airos_tui/core/` | caution | 570 | 10 | PyO3 | Regexes built at runtime (9); Regex features the `regex` crate lacks (7) |
| 0 | `airos_simulator/` | caution | 2223 | 0 | PyO3 | Regex features the `regex` crate lacks (14); String offsets and slicing (12) |
| 1 | `airos_tui/device/` | caution | 8187 | 0 | PyO3 | Hash iteration order (81); String offsets and slicing (73) |
| 2 | `airos_tui/screens/` | caution | 8078 | 0 | PyO3 | String offsets and slicing (48); Hash iteration order (38) |
| 3 | `airos_tui/` | ready | 655 | 61 | PyO3 | String offsets and slicing (3); Dynamic typing (17) |

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config, in the original language's regex syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Number semantics** (Low): Python ints have no width: `&`, `|`, `^` and `>>` work on any size and read a negative number as two's complement with endless sign bits (`(1 << 70) | 1` is exact). A Rust integer has a fixed width: pick `i64`, `i128` or a bignum crate deliberately, and test negative values and values past 64 bits.
- **Integer width and overflow** (Medium): Python ints never overflow; C, Go and Java ints wrap or are undefined on overflow. Pick i64, i128 or a bignum crate deliberately, and use wrapping_* where the source wraps.
- **Division and modulo** (Medium): Python integer `//` and `%` floor toward negative infinity and the remainder takes the sign of the divisor. Rust `/` and `%` truncate. `div_euclid` and `rem_euclid` equal the floor forms only for a positive divisor (`7.div_euclid(-2)` is -3, Python's `7 // -2` is -4): write `q = a / b; if a % b != 0 && (a < 0) != (b < 0) { q - 1 }` and `r = a % b; if r != 0 && (r < 0) != (b < 0) { r + b }`, and record negative divisors. Floats floor too, but the formulas are for ints: `1.0 // 0.1` is 9.0 where `(1.0 / 0.1).floor()` is 10. A zero divisor raises ZeroDivisionError for ints and floats, where Rust panics for ints and gives an infinity or NaN for floats. Ints never overflow in Python, but `i64::MIN / -1` and `i64::MIN % -1` panic in Rust: use `checked_div` for the first and `wrapping_rem` for the second, whose answer is 0.
- **Hash iteration order** (High): Set and map iteration order comes from the source language's hash function. A port cannot reproduce it: sort before output, or make the order part of the contract.
- **Concurrency** (Medium): Threads, goroutines and locks need a design in Rust (channels, Send/Sync), not a line-by-line translation; keep concurrency in the caller where possible.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.

## Whole app

Shape: **server**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| airos-tui: `airos_tui.cli:main` | cli | pyproject.toml scripts |
| airos-tui-simulator: `airos_simulator:main` | cli | pyproject.toml scripts |
| `airos_simulator/server.py` | server | `HTTPServer(` at airos_simulator/server.py:113 |
| `airos_tui/cli.py` | server | `app.run(` at airos_tui/cli.py:693 |

### Every dependency

None.

### Pieces, in port order

- wave 0: `airos_simulator/` (2223 lines)
- wave 0: `airos_tui/core/` (570 lines)
- wave 1: `airos_tui/device/` (8187 lines)
- wave 2: `airos_tui/screens/` (8078 lines)
- wave 3: `airos_tui/` (655 lines)

### Decisions for the user

**D1** (shape): The app is a server, entered through airos-tui (airos_tui.cli:main), airos-tui-simulator (airos_simulator:main), airos_simulator/server.py, airos_tui/cli.py. Port every entry point, in that shape?

> Yes: an axum front door (`app front-door`) takes the server over first

**D2** (error text): `app replay` compares the original's error messages (error bodies) byte for byte. Is their exact wording part of the contract (scripts or users match on it)?

> Keep it exact (the default) when anything reads the messages; otherwise record with `--error-bodies status-only`, so a case that fails with the original's exit code or status passes on other wording

