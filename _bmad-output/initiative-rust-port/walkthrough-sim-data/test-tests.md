# Tests: the unit's tests on other Pythons, and mutations (block 10)

Commit f6cbabf.

## The unit's tests with other Pythons

`cargo test` of `rust/units/sim-data` with `python3` pointing at CPython 3.10.22 (Unicode 13) and 3.14.10 (Unicode 16); 3.15.3 (local) and 3.12.3 (CI) already pass.

```text
== python3 -> 3.10.22 Unicode 13.0.0
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/fingerprints.rs (rust/units/sim-data/target/debug/deps/fingerprints-9d74bb6c16d6e64d)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.45s
     Running tests/py.rs (rust/units/sim-data/target/debug/deps/py-e40d6de99ae834d1)
test py_int_matches_python_int ... FAILED
test helpers_match_python_on_the_bridges_values ... FAILED
thread 'py_int_matches_python_int' (2216048) panicked at tests/py.rs:127:9:
thread 'helpers_match_python_on_the_bridges_values' (2216044) panicked at tests/py.rs:312:9:
test result: FAILED. 6 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.38s
== python3 -> 3.14.10 Unicode 16.0.0
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/fingerprints.rs (rust/units/sim-data/target/debug/deps/fingerprints-9d74bb6c16d6e64d)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.28s
     Running tests/py.rs (rust/units/sim-data/target/debug/deps/py-e40d6de99ae834d1)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.29s
     Running tests/pyrandom.rs (rust/units/sim-data/target/debug/deps/pyrandom-3d5a7f11345a8e67)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
     Running tests/tables.rs (rust/units/sim-data/target/debug/deps/tables-ba75cc718f440370)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s
```

On 3.10 the two failures are one message: 3.10 writes `Exceeds the limit (4300) for integer string conversion`, 3.11 on `Exceeds the limit (4300 digits) …`; the port writes the newer one (the recording's 3.15, CI's 3.12). `--no-fail-fast` on 3.10: `pyrandom` 3/3 and `tables` 3/3 pass, as do the fingerprints.

## Mutations

A scratch copy of the unit (and `core-i18n`), the repository's `airos_simulator` linked beside it; each mutation applied alone, then `cargo test --no-fail-fast` (and, for the export, `rust-anything build` and `diff`).

1. `float_repr` fixed notation up to 17 places; 2. `py_isspace` without U+001C–U+001F; 3. `gauss` without `gauss_next`; 4. `V8_EXTRA`'s `radio.1.acktimeout` 41 → 42; 5. airView's neighbour level 17 → 18; 6. `dumps` leaves U+007F unescaped; 7. `parse_int` ignores NUL; 8. `regdomain_v8`'s DFS code 128 → 64.

```text
mutation 1: failing tests: float_repr_writes_the_golden_cases helpers_match_python_on_the_bridges_values float_repr_matches_python_repr 
mutation 2: failing tests: py_isspace_matches_python_over_every_code_point 
mutation 3: failing tests: airview_fingerprints_match_python draws_match_cpython_bit_for_bit 
mutation 4: failing tests: tables_match_data_py_in_its_order 
mutation 5: failing tests: airview_fingerprints_match_python 
mutation 6: failing tests: helpers_match_python_on_the_bridges_values 
mutation 7: failing tests: helpers_match_python_on_the_bridges_values py_int_matches_python_int 
mutation 8 (export regdomain_v8, DFS code 128 -> 64): failing cargo tests: NONE
592/594 cases match
1 distinct difference in 2 cases:
     2  38ad9626  regdomain_v8: return $[] (value)
              e.g. regdomain_v8(724) at return $[13], char 24: expected "…0 100 A 20 30.0 ⟨1⟩29  1  1", got "…0 100 A 20 30.0 ⟨ ⟩65  1  1" [from inputs (rust/units/sim-data/inputs.jsonl:133)]
```

Every mutation fails a check: the helpers', `Random`'s, the tables' and airView's through `cargo test`; the export's through `diff`, which the gate and CI run (the cargo tests do not cover the exports, the recording does).
