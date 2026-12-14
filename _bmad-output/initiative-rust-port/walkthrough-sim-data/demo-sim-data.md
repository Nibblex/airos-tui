# Demo: the Rust port and the Python original, same calls (block 2)

Commit 4be1302. Rust: a scratch binary linking `airos-tui-sim-data` with `default-features = false` (no PyO3 module), debug build. Python: `python3 -I` (3.15.3) on the repository's `airos_simulator.data`. Both print the same summary; each airView payload is written as `json.dumps(payload, separators=(",", ":"))` writes it, then hashed. The two outputs are identical (`diff` empty).

```text
regdomain_v8(724):
  Spain (ES, 0x0, 724) RD_SIM (0x0, 0) X (gain=0)
  5180 5180  36 A 20 23.0   1  1  1
  5200 5200  40 A 20 23.0   1  1  1
  5220 5220  44 A 20 23.0   1  1  1
  5240 5240  48 A 20 23.0   1  1  1
  5180 5190  36 A 40 23.0   2  1  1
regdomain_v8(999): []
channels_of(' ٤٨٤ '): 25 channels, first {"$tuple":[5180,5180,20,30]}
airview_payload(3, 5745, 20): 134932 bytes, sha256 9a81ceb7457e3e94…
  totalSamples [812, 812, 812, …]
  latestPower  [9, 11, 8, 10, 9, 9, 12, 9, 9, 10, 11, 9, …]
  latestAnze[0] [5, 6, 5, 6, 6, 6, 6, 5, 5, 5, …]
airview_payload(2, 5500, 40): 134747 bytes, sha256 f1aef80dc9fd414d…
  totalSamples [809, 809, 809, …]
  latestPower  [13, 8, 10, 9, 10, 7, 8, 8, 7, 8, 8, 9, …]
  latestAnze[0] [5, 6, 5, 6, 6, 6, 6, 5, 5, 5, …]
airview_payload(9223372036854775807, 5745, 20): 350717 bytes, sha256 19a21180cf824f49…
  totalSamples [36893488142993352704, 36893488142993352704, 36893488142993352704, …]
  latestPower  [8, 11, 10, 7, 7, 9, 9, 8, 8, 7, 11, 10, …]
  latestAnze[0] [5, 6, 5, 6, 6, 6, 6, 5, 5, 5, …]
```

The last payload (frame 2^63 − 1) holds counts past `i64`: the port keeps them as `{"$int": …}`, which `py::dumps` writes as Python writes its unbounded ints.
