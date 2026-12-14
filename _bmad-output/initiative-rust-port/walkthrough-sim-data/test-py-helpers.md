# Test: py.rs's helpers on values the tests do not hold (block 5)

Commit 8a54803. A scratch binary linking `airos-tui-sim-data` (`default-features = false`, debug) reads one bridge value a line and prints `py_type`, `py_str`, `py_repr`, `dumps` (default and compact separators) and `py_int_of`; `python3 -I` (3.15.3) decodes the same markers into Python values and prints `type().__name__`, `str()`, `repr()`, `json.dumps` (both) and `int()`. An instance's `str` and `repr` are not compared (they hold its address).

Values:

```json
{"$dict": [[{"$tuple": [1, 2]}, "a"], ["b", 2]]}
{"$dict": [[1, "a"], [2.5, "b"], [null, "c"], ["s", {"$tuple": []}], [false, 0]]}
{"$dict": [[{"$int": "1180591620717411303424"}, 1], [{"$num": "-Infinity"}, 2], [{"$num": "-0"}, 3]]}
[{"$set": [1, 2]}, {"$set": []}, {"$tuple": [{"$set": [3]}]}]
{"$object": {"$set": [1]}}
{"$object": {"$tuple": [1], "x": 2}}
{"k": {"$num": "NaN"}, "l": [{"$int": "-36893488142993352704"}, -0.0], "t": {"$tuple": [[], {}]}}
[[[[[]]]], {}, {"a": {"b": {"c": []}}}]
1e16
9999999999999998.0
0.0001
9.999999999999999e-05
1.2345678901234568e+17
0.30000000000000004
0.3333333333333333
-1e-300
2.5e-308
1e22
1e21
123456789.0
-12345678901234567.0
"\"'"
"'"
"\""
"a\u007fb c😀\u0000\u001b"
"\\'\\\""
{"$bytes": [39, 34, 92, 0, 127, 255]}
{"$bytes": [34]}
{"$utf16": [100, 55296]}
{"$object": "Point", "attrs": {"x": 1}}
{"$tuple": [{"$num": "NaN"}]}
[{"$bytes": [97]}]
```

Result:

```text
=  {"$dict": [[{"$tuple": [1, 2]}, "a"], ["b", 2]]}
=  {"$dict": [[1, "a"], [2.5, "b"], [null, "c"], ["s", {"$tuple
=  {"$dict": [[{"$int": "1180591620717411303424"}, 1], [{"$num"
=  [{"$set": [1, 2]}, {"$set": []}, {"$tuple": [{"$set": [3]}]}
=  {"$object": {"$set": [1]}}
=  {"$object": {"$tuple": [1], "x": 2}}
=  {"k": {"$num": "NaN"}, "l": [{"$int": "-36893488142993352704
=  [[[[[]]]], {}, {"a": {"b": {"c": []}}}]
=  1e16
=  9999999999999998.0
=  0.0001
=  9.999999999999999e-05
=  1.2345678901234568e+17
=  0.30000000000000004
=  0.3333333333333333
=  -1e-300
=  2.5e-308
DIFFERS  1e22
      int: python ["ok", "10000000000000000000000"]
           rust   ["error", "OverflowError: Python int too large to convert to C long"]
DIFFERS  1e21
      int: python ["ok", "1000000000000000000000"]
           rust   ["error", "OverflowError: Python int too large to convert to C long"]
=  123456789.0
=  -12345678901234567.0
=  "\"'"
=  "'"
=  "\""
=  "a\u007fb c😀\u0000\u001b"
=  "\\'\\\""
=  {"$bytes": [39, 34, 92, 0, 127, 255]}
=  {"$bytes": [34]}
DIFFERS  {"$utf16": [100, 55296]}
      type: python "str"
            rust   "$utf16"
      str: python ["ok", "d\ud800"]
           rust   ["ok", "{\"$utf16\":[100,55296]}"]
      repr: python ["ok", "'d\\ud800'"]
            rust   ["ok", "{\"$utf16\":[100,55296]}"]
      dumps: python ["ok", "\"d\\ud800\""]
             rust   ["error", "TypeError: Object of type $utf16 is not JSON serializable"]
      compact: python ["ok", "\"d\\ud800\""]
               rust   ["error", "TypeError: Object of type $utf16 is not JSON serializable"]
      int: python ["error", "ValueError: invalid literal for int() with base 10: 'd\\ud800'"]
           rust   ["error", "TypeError: int() argument must be a string, a bytes-like object or a real number, not '$utf16'"]
=  {"$object": "Point", "attrs": {"x": 1}}
=  {"$tuple": [{"$num": "NaN"}]}
=  [{"$bytes": [97]}]

29 of 32 values: every helper equal
```

The three differences are the documented ones: `int()` of a float beyond `i64` (`INT_TOO_LARGE`, approved in the plan), and a text with a lone surrogate (`$utf16`), a marker `py.rs` does not read (named by its key); native code holds Rust `String`s, which cannot carry one, so it reaches the helpers only through the bindings, where `_cc` reads both answers as 0.
