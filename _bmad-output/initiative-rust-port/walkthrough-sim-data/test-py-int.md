# Test: py_int on 7,500 perturbed texts and bytes (block 6)

Commit 54243dc. 22 base texts (the story's, padded, signed, underscored, other scripts, the `i64` edges, 4,300 digits, empty), then random edits (replace, delete, duplicate or insert 1 to 3 chars from a pool of digits of several scripts, spaces, signs, `_`, NUL, U+001C/U+001F, superscripts, letters, quotes, emoji), up to 6,000 texts, plus the first 1,500 as UTF-8 `bytes`; seed 20261214. A scratch binary prints `py::py_int_of` of each; `python3 -I` (3.15.3) prints `int()`'s value or exception.

Generator:

```python
"""Perturbed texts and bytes for int(): each base, then random edits (replace, delete,
duplicate, insert) drawn from a pool of digits of several scripts, spaces, signs, underscores,
NUL, separators and letters. Seeded, so the run repeats."""
import json, random, sys
rng = random.Random(20261214)
BASE = ["٣", " 12 ", "1_0", "x", "484", " ٤٨٤ ", "+840", "-724", "0_0_7", "１２", "७२४",
        " \u0085 7　", "\t\n\x0b\x0c\r5\r", "9223372036854775807", "-9223372036854775808",
        "18446744073709551616", "1" * 4300, "1_" * 30 + "1", "𝟒𝟖𝟒", "꧔꧘꧔", "  -0  ", ""]
POOL = list("0123456789_+- .eEx\x00\x1c\x1f\t\n") + ["٣", "۴", "७", "１", "𝟒", "꧔", "²", "①", "Ⅳ",
        " ", "\u0085", " ", "　", "​", "﻿", "−", "＋", "é", "😀", "'", '"', "\\"]
def edit(s):
    s = list(s)
    for _ in range(rng.choice([1, 1, 1, 2, 3])):
        op = rng.choice(["rep", "del", "dup", "ins"]) if s else "ins"
        i = rng.randrange(len(s)) if s else 0
        if op == "rep": s[i] = rng.choice(POOL)
        elif op == "del": del s[i]
        elif op == "dup": s.insert(i, s[i])
        else: s.insert(rng.randrange(len(s) + 1), rng.choice(POOL))
    return "".join(s)
texts = list(BASE)
while len(texts) < 6000:
    texts.append(edit(rng.choice(BASE)))
values = list(texts)
for t in texts[:1500]:
    b = t.encode("utf-8")
    values.append({"$bytes": list(b)})
for v in values:
    print(json.dumps(v))
```

Result:

```text
7500 values: 6981 equal; 519 beyond i64 (documented); 0 NUL after 4,300 digits (documented); 0 other differences
{'ok': 2863, 'ValueError': 4020, 'big': 519, 'ValueError (limit)': 98}
```

Python's answers: 2,863 ints within `i64`, 519 beyond it, 4,020 invalid literals and 98 over the 4,300-digit limit. Every one matches but the 519 beyond `i64`, which give the documented `INT_TOO_LARGE`.
