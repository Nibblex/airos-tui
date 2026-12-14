# Test and demo: airview_payload (block 8)

Commit 5dfd4ae. A scratch binary on `airos-tui-sim-data`'s `airview::airview_payload` (`default-features = false`, debug) against `airos_simulator.data.airview_payload` on `python3 -I` (3.15.3); each payload written as `json.dumps(payload, separators=(",", ":"))` and hashed with sha256.

## Test: 300 combinations outside the fingerprint test

Drawn (seed 8) from frames {0, 1, 2, 3, 4, 5, 10, 99, 3600, 86400, 2^31, −1, −2^31, 2^62} × own frequencies {0, 5000, 5095, 5180, 5500, 5520, 5745, 5825, 5900, 6000, −1, 10^6} × widths {0, 5, 10, 20, 25, 40, 80, 160, −20}: values the simulator never serves too. Rust debug 55 s, Python 16 s.

```text
300 combinations: 300 equal sha256, 0 different []
```

## Demo: what airView hears

`latestPower`'s maximum per 25 MHz (20 points from 5095.625 MHz), as a sparkline: its own channel (`██` near 5745 MHz) and, at frame 0 (`frame % 4 < 2`), the neighbour around 5500 MHz (`▇▇`), gone at frame 2; at 5180 MHz and 80 MHz wide, the own channel spans four buckets. Each line starts with the payload's sha256.

```text
frame 0, 5745 MHz, 20 MHz | frame 2, 5745 MHz, 20 MHz | frame 0, 5180 MHz, 80 MHz
rust b57db7d03356… ▃▃▃▃▃▂▃▃▃▂▄▃▃▃▂▇▇▃▃▂▃▃▂▃▃██▂▂▃▃▂▂
python b57db7d03356… ▃▃▃▃▃▂▃▃▃▂▄▃▃▃▂▇▇▃▃▂▃▃▂▃▃██▂▂▃▃▂▂
rust 15bac745631f… ▃▂▃▂▃▃▂▃▂▃▃▃▃▃▃▂▃▃▂▂▃▃▃▃▂██▃▂▂▃▂▂
python 15bac745631f… ▃▂▃▂▃▃▂▃▂▃▃▃▃▃▃▂▃▃▂▂▃▃▃▃▂██▃▂▂▃▂▂
rust ff820d3e1a44… ▃████▂▃▃▃▂▄▃▃▃▂▇▇▃▃▂▃▃▂▃▃▃▃▂▂▃▃▂▂
python ff820d3e1a44… ▃████▂▃▃▃▂▄▃▃▃▂▇▇▃▃▂▃▃▂▃▃▃▃▂▂▃▃▂▂
```
