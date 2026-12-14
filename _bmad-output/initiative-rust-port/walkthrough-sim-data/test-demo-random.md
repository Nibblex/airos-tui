# Test and demo: CPython's Random (block 7)

Commit 5dfd4ae. A scratch binary on `airos-tui-sim-data`'s `pyrandom::Random` (`default-features = false`, debug) against `random.Random` on `python3 -I` (3.15.3).

## Test: interleaved draws

Nine seeds (0, 1, 7, 42, −3, 2^40, 2^63 − 1, −2^63, 123456789), each with 3,000 draws on one generator, mixed at random (seed 1214): `random()`, `gauss(mu, sigma)` with several means and deviations, and `getrandbits(k)` with k from 0 to 200, so `gauss_next` has to survive draws of the other kinds. Floats compared by their bits, `getrandbits` by its value.

```text
9 seeds, 27000 interleaved draws ({'g': 11677, 'b': 7655, 'r': 7668}): 27000 equal, 0 different
```

## Demo: the tokens of `--seed 1` (C5)

C5 draws each session id and token as `getrandbits(128)` in 32 lowercase hex digits, airOS 8's login drawing the session id, then the CSRF token. These are the simulator's deterministic test values, not secrets.

```text
rust    login 1: session id    cd613e30d8f16adf91b7584a2265b1f5
rust    login 1: CSRF token    1e2feb89414c343c1027c4d1c386bbc4
rust    login 2: session id    78e510617311d8a3c2ce6f447ed4d57b
rust    login 2: CSRF token    35bf992dc9e9c616612e7696a6cecc1b
python  login 1: session id    cd613e30d8f16adf91b7584a2265b1f5
python  login 1: CSRF token    1e2feb89414c343c1027c4d1c386bbc4
python  login 2: session id    78e510617311d8a3c2ce6f447ed4d57b
python  login 2: CSRF token    35bf992dc9e9c616612e7696a6cecc1b
```
