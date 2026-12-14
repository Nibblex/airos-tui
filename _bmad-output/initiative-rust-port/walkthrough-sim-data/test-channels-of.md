# Test: channels_of on inputs the recording does not hold (block 3)

Commit 4be1302. The built PyO3 module (`rust/units/sim-data/python/airos_tui_sim_data`, the bridge then the Rust port) against `airos_simulator.data`, on `python3 -I` 3.15.3: each input through both, the answers compared (value, or exception class and text).

Script:

```python
"""channels_of through the built PyO3 module (the bridge, then the Rust port) against the
original, on inputs the recording does not hold."""
import json, sys
from decimal import Decimal
from fractions import Fraction
root = sys.argv[1]
sys.path.insert(0, root)
sys.path.insert(0, root + "/rust/units/sim-data/python")
from airos_simulator import data
import airos_tui_sim_data as port

class WithInt:
    def __int__(self): return 484
class WithIndex:
    def __index__(self): return 840

CASES = [
    "٤٨٤\x00", "＋484", "+484", " 840 ", " 724　", "7_2_4", "0724", "00840", "٧٢٤",
    "७२४", "꧔꧘꧔", "𝟟𝟚𝟜", "724\n", "724\r\n", "\x0c724\x0b", "\x1c724", "724\x1f", "７２４",
    "-484", "4 84", "4__84", "", "  ", "\ud800", "1" * 4301, "1" * 30,
    b"840", b" 840\n", b"8_40", b"\xd9\xa4", bytearray(b"724"), memoryview(b"724"),
    484.99, -0.0, 1e20, float("nan"), float("-inf"), True, False, None, 2**64, -2**70,
    (484,), [484], {484}, frozenset(), {"cc": 484}, {1: 2},
    Decimal("724.9"), Fraction(1449, 2), WithInt(), WithIndex(),
]

def run(f, x):
    try:
        return "ok", f(x)
    except Exception as e:
        return "error", f"{type(e).__name__}: {e}"

same = diff = 0
for x in CASES:
    a, b = run(data.channels_of, x), run(port.channels_of, x)
    ok = a == b
    same += ok
    diff += not ok
    show = lambda r: r[1] if r[0] == "error" else f"{len(r[1])} channels" + (f", first {r[1][0]}" if r[1] else "")
    print(f"{'=' if ok else 'DIFFERS'}  {x!r:28.28}  python: {show(a)}" + ("" if ok else f"  |  rust: {show(b)}"))
print(f"\n{same} equal, {diff} different")
print("\nregdomain_v8 with text, as web8 passes it:")
for x in ["840", None]:
    print(f"  {x!r}: python {run(data.regdomain_v8, x)[1][:1]}  |  rust {run(port.regdomain_v8, x)[1]!s:.90}")
```

Output:

```text
=  '٤٨٤\x00'                     python: 0 channels
=  '＋484'                        python: 0 channels
=  '+484'                        python: 25 channels, first (5180, 5180, 20, 30)
=  ' 840 '                       python: 25 channels, first (5180, 5180, 20, 36)
=  '\u2003724\u3000'             python: 20 channels, first (5180, 5180, 20, 23)
=  '7_2_4'                       python: 20 channels, first (5180, 5180, 20, 23)
=  '0724'                        python: 20 channels, first (5180, 5180, 20, 23)
=  '00840'                       python: 25 channels, first (5180, 5180, 20, 36)
=  '٧٢٤'                         python: 20 channels, first (5180, 5180, 20, 23)
=  '७२४'                         python: 20 channels, first (5180, 5180, 20, 23)
=  '꧔꧘꧔'                         python: 25 channels, first (5180, 5180, 20, 30)
=  '𝟟𝟚𝟜'                         python: 20 channels, first (5180, 5180, 20, 23)
=  '724\n'                       python: 20 channels, first (5180, 5180, 20, 23)
=  '724\r\n'                     python: 20 channels, first (5180, 5180, 20, 23)
=  '\x0c724\x0b'                 python: 20 channels, first (5180, 5180, 20, 23)
=  '\x1c724'                     python: 0 channels
=  '724\x1f'                     python: 0 channels
=  '７２４'                         python: 20 channels, first (5180, 5180, 20, 23)
=  '-484'                        python: 0 channels
=  '4 84'                        python: 0 channels
=  '4__84'                       python: 0 channels
=  ''                            python: 0 channels
=  '  '                          python: 0 channels
=  '\ud800'                      python: 0 channels
=  '111111111111111111111111111  python: 0 channels
=  '111111111111111111111111111  python: 0 channels
=  b'840'                        python: 25 channels, first (5180, 5180, 20, 36)
=  b' 840\n'                     python: 25 channels, first (5180, 5180, 20, 36)
=  b'8_40'                       python: 25 channels, first (5180, 5180, 20, 36)
=  b'\xd9\xa4'                   python: 0 channels
=  bytearray(b'724')             python: 20 channels, first (5180, 5180, 20, 23)
=  <memory at 0x7f9b713d00>      python: 20 channels, first (5180, 5180, 20, 23)
=  484.99                        python: 25 channels, first (5180, 5180, 20, 30)
=  -0.0                          python: 0 channels
=  1e+20                         python: 0 channels
=  nan                           python: 0 channels
=  -inf                          python: OverflowError: cannot convert float infinity to integer
=  True                          python: 0 channels
=  False                         python: 0 channels
=  None                          python: 0 channels
=  18446744073709551616          python: 0 channels
=  -1180591620717411303424       python: 0 channels
=  (484,)                        python: 0 channels
=  [484]                         python: 0 channels
=  {484}                         python: 0 channels
=  frozenset()                   python: 0 channels
=  {'cc': 484}                   python: 0 channels
=  {1: 2}                        python: 0 channels
DIFFERS  Decimal('724.9')              python: 20 channels, first (5180, 5180, 20, 23)  |  rust: TypeError: unsupported argument type Decimal
DIFFERS  Fraction(1449, 2)             python: 20 channels, first (5180, 5180, 20, 23)  |  rust: TypeError: unsupported argument type Fraction
DIFFERS  <__main__.WithInt object at   python: 25 channels, first (5180, 5180, 20, 30)  |  rust: 0 channels
DIFFERS  <__main__.WithIndex object a  python: 25 channels, first (5180, 5180, 20, 36)  |  rust: 0 channels

48 equal, 4 different

regdomain_v8 with text, as web8 passes it:
  '840': python ['United States (US, 0x0, 840) RD_SIM (0x0, 0) X (gain=0)']  |  rust TypeError: 'str' object cannot be interpreted as an integer
  None: python []  |  rust TypeError: 'NoneType' object cannot be interpreted as an integer
```

The four differences are values the bridge cannot carry as what they are: `Decimal` and `Fraction` stop in the binding (`pyconv.rs`), and an object with `__int__` or `__index__` crosses as an instance, which the port reads as `TypeError` (0). The simulator passes `_cc` only texts, `None` and ints. `regdomain_v8` takes an `int` (the bridge's type): a text stops in the binding, so native callers apply `tables::cc` first (note on story 6).
