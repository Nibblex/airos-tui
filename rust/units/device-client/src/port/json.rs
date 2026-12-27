//! `json.loads` of CPython 3.15 (its C scanner), as `_json` reads what an antenna answers: the
//! bridge's values, with `$int` for an int past `i64`, `$num` for NaN, the infinities and -0.0,
//! and `$object` around a dict that reads like one of the bridge's markers.
//!
//! Two known differences, which no antenna reaches (`docs/design.md`): past 1,000 nested arrays or
//! objects it raises the `RecursionError` of Python up to 3.13, at their limit (CPython 3.15 goes on
//! as far as its C stack allows; dropping a deeper `Value`, which recurses, could overflow a
//! thread's 2 MiB stack), and an escaped lone surrogate becomes U+FFFD, which a Rust `String` holds
//! in its place.

use serde_json::{Map, Value, json};

/// The most arrays and objects inside one another.
const DEPTH: usize = 1_000;

/// The keys of the bridge's markers: a dict that holds one alone crosses under `$object`.
const MARKERS: [&str; 24] = [
    "$bytes",
    "$codepoints",
    "$complex",
    "$cycle",
    "$date",
    "$datetime",
    "$decimal",
    "$dict",
    "$float",
    "$fraction",
    "$int",
    "$num",
    "$numpy",
    "$object",
    "$path",
    "$range",
    "$repr",
    "$set",
    "$time",
    "$timedelta",
    "$tuple",
    "$undefined",
    "$utf16",
    "$uuid",
];

/// Why a text is no JSON: what Python's `ValueError` is, or its `RecursionError`, which names
/// what it was decoding.
enum Fail {
    Invalid,
    Deep(&'static str),
}

/// An array or an object still open, with the key of the value that it waits for.
enum Open {
    List(Vec<Value>),
    Dict(Map<String, Value>, String),
}

/// `json.loads(data.decode("utf-8-sig", "replace"))`, `None` where it raises `ValueError`: what
/// `_json` gives. Bytes that are no UTF-8 become U+FFFD, as Python's `replace` makes them.
pub fn decode(data: &[u8]) -> Result<Option<Value>, String> {
    let data = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data);
    loads(&String::from_utf8_lossy(data))
}

/// `json.loads(text)`: `None` where it raises `ValueError`; `Err` for its `RecursionError`.
pub fn loads(text: &str) -> Result<Option<Value>, String> {
    // (a byte order mark is an error of its own)
    if text.starts_with('\u{feff}') {
        return Ok(None);
    }
    let mut scanner = Scanner { text, at: 0 };
    match scanner.document() {
        Ok(value) => Ok(Some(value)),
        Err(Fail::Invalid) => Ok(None),
        Err(Fail::Deep(what)) => Err(format!(
            "RecursionError: maximum recursion depth exceeded while decoding a JSON {what} from a \
             unicode string"
        )),
    }
}

/// A float as the bridge carries it.
fn float(x: f64) -> Value {
    if x.is_nan() {
        json!({"$num": "NaN"})
    } else if x.is_infinite() {
        json!({"$num": if x > 0.0 { "Infinity" } else { "-Infinity" }})
    } else if x == 0.0 && x.is_sign_negative() {
        json!({"$num": "-0"})
    } else {
        json!(x)
    }
}

/// A dict as the bridge carries it.
fn dict(map: Map<String, Value>) -> Value {
    let marker = match map.len() {
        1 => map.keys().all(|key| MARKERS.contains(&key.as_str())),
        2 => {
            (map.contains_key("$object") && map.contains_key("attrs"))
                || (map.contains_key("$repr") && map.contains_key("text"))
        }
        _ => false,
    };
    if marker {
        json!({ "$object": map })
    } else {
        Value::Object(map)
    }
}

/// Where the scanner is in the text: always at a char's start, since it stops only at ASCII.
struct Scanner<'a> {
    text: &'a str,
    at: usize,
}

impl Scanner<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        self.at += usize::from(found);
        found
    }

    fn word(&mut self, word: &str) -> bool {
        let found = self.text[self.at..].starts_with(word);
        if found {
            self.at += word.len();
        }
        found
    }

    /// JSON's white space, which is not Python's.
    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    /// The whole text: one value, white space around it. Arrays and objects are kept open on a
    /// stack, so that the depth costs no Rust stack.
    fn document(&mut self) -> Result<Value, Fail> {
        let mut open: Vec<Open> = Vec::new();
        'value: loop {
            self.ws();
            let mut value = match self.peek() {
                Some(b @ (b'[' | b'{')) => {
                    let list = b == b'[';
                    if open.len() >= DEPTH {
                        return Err(Fail::Deep(if list { "array" } else { "object" }));
                    }
                    self.at += 1;
                    self.ws();
                    if list && !self.eat(b']') {
                        open.push(Open::List(Vec::new()));
                        continue 'value;
                    }
                    if !list && !self.eat(b'}') {
                        let key = self.key()?;
                        open.push(Open::Dict(Map::new(), key));
                        continue 'value;
                    }
                    if list {
                        Value::Array(Vec::new())
                    } else {
                        Value::Object(Map::new())
                    }
                }
                Some(b'"') => {
                    self.at += 1;
                    Value::String(self.string()?)
                }
                _ => self.scalar()?,
            };
            // (the value goes in what holds it, which may end with it)
            loop {
                self.ws();
                match open.last_mut() {
                    None if self.at == self.text.len() => return Ok(value),
                    None => return Err(Fail::Invalid),
                    Some(Open::List(items)) => {
                        items.push(value);
                        if self.eat(b',') {
                            continue 'value;
                        }
                        if !self.eat(b']') {
                            return Err(Fail::Invalid);
                        }
                    }
                    Some(Open::Dict(map, key)) => {
                        map.insert(std::mem::take(key), value);
                        if self.eat(b',') {
                            self.ws();
                            *key = self.key()?;
                            continue 'value;
                        }
                        if !self.eat(b'}') {
                            return Err(Fail::Invalid);
                        }
                    }
                }
                value = match open.pop() {
                    Some(Open::List(items)) => Value::Array(items),
                    Some(Open::Dict(map, _)) => dict(map),
                    None => return Err(Fail::Invalid),
                };
            }
        }
    }

    /// A key and its colon.
    fn key(&mut self) -> Result<String, Fail> {
        if !self.eat(b'"') {
            return Err(Fail::Invalid);
        }
        let key = self.string()?;
        self.ws();
        if !self.eat(b':') {
            return Err(Fail::Invalid);
        }
        Ok(key)
    }

    /// The rest of a string, after its opening quote. A control char in it is an error.
    fn string(&mut self) -> Result<String, Fail> {
        let mut out = String::new();
        loop {
            let start = self.at;
            while self
                .peek()
                .is_some_and(|b| b != b'"' && b != b'\\' && b >= 0x20)
            {
                self.at += 1;
            }
            out.push_str(&self.text[start..self.at]);
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.at += 1;
                    out.push(self.escape()?);
                }
                _ => return Err(Fail::Invalid),
            }
        }
    }

    fn escape(&mut self) -> Result<char, Fail> {
        let byte = self.peek().ok_or(Fail::Invalid)?;
        self.at += 1;
        Ok(match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => return self.unicode(),
            _ => return Err(Fail::Invalid),
        })
    }

    /// The four hex digits at `at`.
    fn hex4(&self, at: usize) -> Option<u32> {
        let digits = self.text.get(at..at + 4)?;
        let hex = digits.bytes().all(|b| b.is_ascii_hexdigit());
        hex.then(|| u32::from_str_radix(digits, 16).ok())?
    }

    /// A `\uXXXX`, joined to the next one where they are a surrogate pair.
    fn unicode(&mut self) -> Result<char, Fail> {
        let unit = self.hex4(self.at).ok_or(Fail::Invalid)?;
        self.at += 4;
        if (0xd800..0xdc00).contains(&unit) && self.text[self.at..].starts_with("\\u") {
            let low = self.hex4(self.at + 2).ok_or(Fail::Invalid)?;
            if (0xdc00..0xe000).contains(&low) {
                self.at += 6;
                let joined = 0x10000 + ((unit - 0xd800) << 10) + (low - 0xdc00);
                return Ok(char::from_u32(joined).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
        }
        // (a lone surrogate: the known difference)
        Ok(char::from_u32(unit).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    /// `null`, `true`, `false`, Python's three constants, or a number.
    fn scalar(&mut self) -> Result<Value, Fail> {
        // (each value is made only for its word: every number comes through here too)
        Ok(if self.word("null") {
            Value::Null
        } else if self.word("true") {
            Value::Bool(true)
        } else if self.word("false") {
            Value::Bool(false)
        } else if self.word("NaN") {
            float(f64::NAN)
        } else if self.word("Infinity") {
            float(f64::INFINITY)
        } else if self.word("-Infinity") {
            float(f64::NEG_INFINITY)
        } else {
            return self.number();
        })
    }

    /// A number as the C scanner reads it: an int, or a float with a fraction or an exponent
    /// (which it leaves for what follows when no digit comes after it). An int of more than
    /// 4,300 digits is `int()`'s `ValueError`.
    fn number(&mut self) -> Result<Value, Fail> {
        let bytes = self.text.as_bytes();
        let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
        let start = self.at;
        let mut i = start + usize::from(self.peek() == Some(b'-'));
        match bytes.get(i) {
            Some(b'0') => i += 1,
            Some(b'1'..=b'9') => {
                while digit(i) {
                    i += 1;
                }
            }
            _ => return Err(Fail::Invalid),
        }
        let mut is_float = false;
        if bytes.get(i) == Some(&b'.') && digit(i + 1) {
            is_float = true;
            i += 1;
            while digit(i) {
                i += 1;
            }
        }
        if matches!(bytes.get(i), Some(b'e' | b'E')) {
            let mut j = i + 1;
            j += usize::from(matches!(bytes.get(j), Some(b'-' | b'+')));
            let first = j;
            while digit(j) {
                j += 1;
            }
            if j > first {
                is_float = true;
                i = j;
            }
        }
        self.at = i;
        let text = &self.text[start..i];
        if is_float {
            return text.parse().map(float).map_err(|_| Fail::Invalid);
        }
        if text.trim_start_matches('-').len() > 4300 {
            return Err(Fail::Invalid);
        }
        Ok(match text.parse::<i64>() {
            Ok(n) => Value::from(n),
            Err(_) => json!({ "$int": text }),
        })
    }
}
