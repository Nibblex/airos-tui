# Rust migration plan: airos-tui (Python)

1 package, 58 source files (19698 lines), 37 test files, 0 UI files, grouped into 3 units.

> Planned: everything. Left out: files `--exclude` matches: 14 files (`_bmad/method/scripts/`, `_bmad/scripts/`). `--package`, `--include` and `--exclude` choose what is planned.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 0 | 3 | 0 | 0 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `airos_tui/core/` | 566 | 40 | 13 | 1 | PyO3 | Regexes built at runtime (9); Regex features the `regex` crate lacks (7); Hash iteration order (5) |
| 2 | `airos_simulator/` | 2223 | 30 | 0 | 1 | PyO3 | Regex features the `regex` crate lacks (14); String offsets and slicing (12); Hash iteration order (3) |
| 3 | `airos_tui/` | 16909 | 30 | 0 | 4 | PyO3 | String offsets and slicing (124); Hash iteration order (119); Regex features the `regex` crate lacks (34) |

### `airos_tui/core/`

566 lines in 6 files, wave 0, priority 40, readiness 13, bridge **PyO3**.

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

### `airos_tui/`

16909 lines in 41 files, wave 1, priority 30, readiness 0, bridge **PyO3**.

- One unit with `airos_tui/device/`, `airos_tui/screens/`: they import each other, so they are ported together.
- Imports `airos_tui/core/`: port it first, or port them together.
- 4 test files import it directly.
- Status caution: listed under start here only because fewer than three units are ready. Read its risks before you pick it.
- String offsets and slicing x124: `airos_tui/cli.py:345`, `airos_tui/cli.py:371`, `airos_tui/cli.py:579`
- Hash iteration order x119: `airos_tui/device/advnet.py:32`, `airos_tui/device/advnet.py:33`, `airos_tui/device/advnet.py:35`
- Regex features the `regex` crate lacks x34: `airos_tui/device/advnet.py:251`, `airos_tui/device/client.py:69`, `airos_tui/device/client.py:79`
- Regexes built at runtime x12: `airos_tui/device/client.py:471`, `airos_tui/device/firewall.py:73`, `airos_tui/device/firewall.py:139`
- Dynamic typing x301: `airos_tui/cli.py:34`, `airos_tui/cli.py:40`, `airos_tui/cli.py:41`
- Division and modulo x38: `airos_tui/device/airview.py:166`, `airos_tui/device/airview.py:247`, `airos_tui/device/airview.py:290`
- State outside the arguments (globals, environment) x14: `airos_tui/__main__.py:6`, `airos_tui/cli.py:446`, `airos_tui/screens/app.py:236`
- Integer width and overflow x9: `airos_tui/device/airview.py:228`, `airos_tui/device/dhcp.py:47`, `airos_tui/device/dhcp.py:51`
- Concurrency x6: `airos_tui/cli.py:92`, `airos_tui/cli.py:94`, `airos_tui/cli.py:96`
- Generators x2: `airos_tui/cli.py:549`
- Class inheritance x2: `airos_tui/device/limits.py:42`, `airos_tui/screens/app.py:40`
- Number semantics x352: `airos_tui/cli.py:149`, `airos_tui/cli.py:170`, `airos_tui/cli.py:192`
- Exceptions x300: `airos_tui/cli.py:43`, `airos_tui/cli.py:58`, `airos_tui/cli.py:83`
- Clock and random numbers x56: `airos_tui/cli.py:429`, `airos_tui/cli.py:437`, `airos_tui/device/airview.py:354`

## Why these picks, and what is left to decide

- `airos_tui/core/`: Pick 1 of 3: priority 40, readiness 13, 566 lines, status caution.
  - Status caution: read its risks before you pick it.
  - 14 of 31 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `airos_tui/core/config.py:11`, `airos_tui/core/config.py:32`, `airos_tui/core/config.py:42`, `airos_tui/core/config.py:37`, `airos_tui/core/config.py:48`.
- `airos_simulator/`: Pick 2 of 3: priority 30, readiness 0, 2223 lines, status caution.
  - Ties with `airos_tui/` on priority; it comes first by its earlier wave. If the user needs `airos_tui/` sooner, take that one first.
  - Status caution: read its risks before you pick it.
  - 8 of 24 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `airos_simulator/data.py:16`, `airos_simulator/device.py:25`, `airos_simulator/device.py:185`, `airos_simulator/cfgfile.py:27`, `airos_simulator/cli.py:14`.
- `airos_tui/`: Pick 3 of 3: priority 30, readiness 0, 16909 lines, status caution, and takes in `airos_tui/device/`, `airos_tui/screens/` that it imports in a cycle.
  - Status caution: read its risks before you pick it.
  - 27 of 360 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `airos_tui/cli.py:345`, `airos_tui/cli.py:371`, `airos_tui/cli.py:579`, `airos_tui/device/advnet.py:32`, `airos_tui/device/advnet.py:33`.

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. airos-tui (`.`, portable, 37 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `airos_tui/core/` | caution | 566 | 13 | PyO3 | Regexes built at runtime (9); Regex features the `regex` crate lacks (7) |
| 0 | `airos_simulator/` | caution | 2223 | 0 | PyO3 | Regex features the `regex` crate lacks (14); String offsets and slicing (12) |
| 1 | `airos_tui/` | caution | 16909 | 0 | PyO3 | String offsets and slicing (124); Hash iteration order (119) |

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
| `airos_tui/cli.py` | server | `app.run(` at airos_tui/cli.py:680 |

### Every dependency

None.

### Pieces, in port order

- wave 0: `airos_simulator/` (2223 lines)
- wave 0: `airos_tui/core/` (566 lines)
- wave 1: `airos_tui/`, `airos_tui/device/`, `airos_tui/screens/`, tangled: one piece (16909 lines)

### Decisions for the user

**D1** (shape): The app is a server, entered through airos-tui (airos_tui.cli:main), airos-tui-simulator (airos_simulator:main), airos_simulator/server.py, airos_tui/cli.py. Port every entry point, in that shape?

> Yes: an axum front door (`app front-door`) takes the server over first

**D2** (error text): `app replay` compares the original's error messages (error bodies) byte for byte. Is their exact wording part of the contract (scripts or users match on it)?

> Keep it exact (the default) when anything reads the messages; otherwise record with `--error-bodies status-only`, so a case that fails with the original's exit code or status passes on other wording

**D3** (tangled units): airos_tui/, airos_tui/device/, airos_tui/screens/ import each other (16909 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

