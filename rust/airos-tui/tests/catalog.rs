//! The catalog test (spine AD-17; E02's C13; INV-9): every msgid literal of the Rust code has a
//! Spanish entry, the Rust copy of the catalog keeps the Python's entries (until E09), and only one
//! crate holds it, which only the product crates take (AD-35).
//!
//! It reads every `.rs` file under `rust/` but those in a `target/` folder and the bindings that
//! rust-anything generates directly in `units/*/src/` (`lib.rs`, `js.rs`, `pyconv.rs`, `pynum.rs`).
//! A small lexer skips comments, strings, raw strings and char literals, finds the identifiers `tr`
//! and `n_` followed by `(`, and takes as a msgid a string literal that comes first in the call, or
//! a `concat!` of string literals there. Each must be a key of `airos-tui-catalog`'s `es.json`.
//! Each key of `airos_tui/locales/es.json` must be in that copy, with the same value; keys only the
//! Rust copy has are the Rust code's own messages (E01-REQ-24.1).
//!
//! A test that needs a msgid with no entry passes it through a variable, which this test does not
//! read. The tests below that write such calls put them in scratch trees. The helpers return errors
//! rather than panic: clippy.toml lets only the tests themselves unwrap.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The Rust catalog, from `rust/`.
const CATALOG: &str = "crates/airos-tui-catalog/locales/es.json";

type Catalog = HashMap<String, String>;
type Result<T> = std::result::Result<T, String>;

/// The files rust-anything generates in a unit's `src/`, not read.
const GENERATED: [&str; 4] = ["lib.rs", "js.rs", "pyconv.rs", "pynum.rs"];

/// `rust/`, the folder above this package's.
fn rust_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// `result`, its error led by `path`.
fn at<T, E: std::fmt::Display>(path: &Path, result: std::result::Result<T, E>) -> Result<T> {
    result.map_err(|e| format!("{}: {e}", path.display()))
}

fn read_catalog(path: &Path) -> Result<Catalog> {
    let text = at(path, fs::read_to_string(path))?;
    at(path, serde_json::from_str(&text))
}

/// A msgid literal: the file, relative to the scanned folder, its line, and its text.
#[derive(Debug, PartialEq, Eq)]
struct Msgid {
    file: String,
    line: usize,
    text: String,
}

/// Every msgid literal of the `.rs` files under `root`, file by file in path order.
fn scan(root: &Path) -> Result<Vec<Msgid>> {
    let mut found = Vec::new();
    for file in sources(root)? {
        let path = root.join(&file);
        let source = at(&path, fs::read_to_string(&path))?.replace("\r\n", "\n");
        let tokens = at(&path, Lexer::new(&source).tokens())?;
        for (at, token) in tokens.iter().enumerate() {
            if let (_, Token::Ident(name)) = token
                && matches!(name.as_str(), "tr" | "n_")
                && let Some((line, text)) = literal(&tokens[at + 1..])
            {
                found.push(Msgid {
                    file: file.to_string_lossy().into_owned(),
                    line,
                    text,
                });
            }
        }
    }
    Ok(found)
}

/// The msgid that a call's tokens, from its `(`, start with: a string literal, or a `concat!` of
/// string literals alone, as a msgid that the Python writes in pieces is ported (the pieces of
/// the original, so that gate's `literals` finds them there); and the line where it starts.
fn literal(tokens: &[(usize, Token)]) -> Option<(usize, String)> {
    let (_, Token::Other('(')) = tokens.first()? else {
        return None;
    };
    match &tokens[1..] {
        [(line, Token::Str(text)), ..] => Some((*line, text.clone())),
        [
            (line, Token::Ident(name)),
            (_, Token::Other('!')),
            (_, Token::Other('(')),
            ..,
        ] if name == "concat" => {
            let mut text = String::new();
            for (i, (_, token)) in tokens[4..].iter().enumerate() {
                match (i % 2, token) {
                    (0, Token::Str(piece)) => text.push_str(piece),
                    (_, Token::Other(')')) => return Some((*line, text)),
                    (1, Token::Other(',')) => {}
                    _ => return None,
                }
            }
            None
        }
        _ => None,
    }
}

/// The msgid literals under `root` that `catalog` has no entry for.
fn unknown_msgids(root: &Path, catalog: &Catalog) -> Result<Vec<Msgid>> {
    let mut found = scan(root)?;
    found.retain(|msgid| !catalog.contains_key(&msgid.text));
    Ok(found)
}

/// The `.rs` files under `root` that the check reads, relative to it and sorted.
fn sources(root: &Path) -> Result<Vec<PathBuf>> {
    files(root, |file| {
        file.extension().is_some_and(|extension| extension == "rs") && !generated(file)
    })
}

/// The files under `root` that `wanted` takes, relative to it and sorted, but those in a `target/`
/// folder.
fn files(root: &Path, wanted: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        let path = root.join(&folder);
        for entry in at(&path, fs::read_dir(&path))? {
            let entry = at(&path, entry)?;
            let relative = folder.join(entry.file_name());
            let kind = at(&entry.path(), entry.file_type())?;
            if kind.is_dir() && entry.file_name() != "target" {
                folders.push(relative);
            } else if kind.is_file() && wanted(&relative) {
                files.push(relative);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Whether `file`, relative to `rust/`, is one of the bindings that rust-anything writes in
/// `units/*/src/`.
fn generated(file: &Path) -> bool {
    let parts: Vec<String> = file
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect();
    matches!(parts.as_slice(), [units, _, src, name]
        if units == "units" && src == "src" && GENERATED.contains(&name.as_str()))
}

/// The keys of `python` that `rust` lacks or holds with another value, sorted.
fn out_of_step(python: &Catalog, rust: &Catalog) -> Vec<String> {
    let mut wrong: Vec<String> = python
        .iter()
        .filter_map(|(key, value)| match rust.get(key) {
            None => Some(format!("missing: {key:?}")),
            Some(other) if other != value => Some(format!(
                "changed: {key:?}: {value:?} in Python, {other:?} in Rust"
            )),
            Some(_) => None,
        })
        .collect();
    wrong.sort();
    wrong
}

#[derive(Debug, PartialEq, Eq)]
enum Token {
    Ident(String),
    /// A string or raw string literal, decoded. Byte and C strings are `Other`.
    Str(String),
    Other(char),
}

/// A Rust lexer just good enough for msgids: identifiers, string literals, and every other
/// char as a token of its own, with comments, char literals and lifetimes skipped.
struct Lexer {
    chars: Vec<char>,
    at: usize,
    line: usize,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Lexer {
            chars: source.chars().collect(),
            at: 0,
            line: 1,
        }
    }

    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn starts_with(&self, text: &str) -> bool {
        text.chars()
            .enumerate()
            .all(|(i, c)| self.peek(i) == Some(c))
    }

    /// The char under the cursor, moving past it and counting lines.
    fn bump(&mut self) -> Result<char> {
        let c = self
            .peek(0)
            .ok_or_else(|| format!("line {}: unexpected end", self.line))?;
        self.at += 1;
        if c == '\n' {
            self.line += 1;
        }
        Ok(c)
    }

    /// The tokens, each with the line where it starts.
    fn tokens(mut self) -> Result<Vec<(usize, Token)>> {
        let mut tokens = Vec::new();
        while let Some(c) = self.peek(0) {
            let line = self.line;
            if c.is_whitespace() {
                self.bump()?;
            } else if self.starts_with("//") {
                while self.peek(0).is_some_and(|c| c != '\n') {
                    self.bump()?;
                }
            } else if self.starts_with("/*") {
                self.block_comment()?;
            } else if c == '"' {
                tokens.push((line, Token::Str(self.string()?)));
            } else if c == '\'' {
                self.quote()?;
            } else if c == '_' || c.is_alphanumeric() {
                if let Some(token) = self.word()? {
                    tokens.push((line, token));
                }
            } else {
                tokens.push((line, Token::Other(self.bump()?)));
            }
        }
        Ok(tokens)
    }

    /// A block comment, nested ones included, skipped.
    fn block_comment(&mut self) -> Result<()> {
        let mut depth = 0;
        loop {
            if self.starts_with("/*") {
                depth += 1;
                self.at += 2;
            } else if self.starts_with("*/") {
                depth -= 1;
                self.at += 2;
                if depth == 0 {
                    return Ok(());
                }
            } else {
                self.bump()?;
            }
        }
    }

    /// A word: an identifier, a keyword or a number; or the prefix of a raw, byte or C string,
    /// read here with its string; or `r#` of a raw identifier. `None` for a byte char's `b`.
    fn word(&mut self) -> Result<Option<Token>> {
        let start = self.at;
        while self
            .peek(0)
            .is_some_and(|c| c == '_' || c.is_alphanumeric())
        {
            self.at += 1;
        }
        let word: String = self.chars[start..self.at].iter().collect();
        let next = self.peek(0);
        Ok(Some(match (word.as_str(), next) {
            ("r" | "br" | "cr", Some('"' | '#')) if self.raw_string_ahead() => {
                let text = self.raw_string()?;
                if word == "r" {
                    Token::Str(text)
                } else {
                    Token::Other('"')
                }
            }
            ("b" | "c", Some('"')) => {
                self.string()?;
                Token::Other('"')
            }
            ("b", Some('\'')) => return Ok(None),
            ("r", Some('#')) => {
                self.at += 1;
                return self.word();
            }
            _ => Token::Ident(word),
        }))
    }

    fn raw_string_ahead(&self) -> bool {
        let hashes = (0..).take_while(|&i| self.peek(i) == Some('#')).count();
        self.peek(hashes) == Some('"')
    }

    /// A raw string from its `#`s, the cursor past its end.
    fn raw_string(&mut self) -> Result<String> {
        let mut hashes = 0;
        while self.peek(0) == Some('#') {
            hashes += 1;
            self.at += 1;
        }
        self.bump()?; // the opening quote
        let close: String = std::iter::once('"')
            .chain("#".repeat(hashes).chars())
            .collect();
        let mut text = String::new();
        while !self.starts_with(&close) {
            text.push(self.bump()?);
        }
        self.at += close.chars().count();
        Ok(text)
    }

    /// A string literal from its opening quote, decoded, the cursor past its end.
    fn string(&mut self) -> Result<String> {
        self.bump()?;
        let mut text = String::new();
        loop {
            match self.bump()? {
                '"' => return Ok(text),
                '\\' => {
                    if let Some(c) = self.escape()? {
                        text.push(c);
                    }
                }
                c => text.push(c),
            }
        }
    }

    /// The char an escape stands for, its `\` already read; `None` for `\` and a newline,
    /// which skips the whitespace after it.
    fn escape(&mut self) -> Result<Option<char>> {
        let line = self.line;
        let c = match self.bump()? {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            '0' => '\0',
            c @ ('\\' | '\'' | '"') => c,
            'x' => {
                let hex: String = [self.bump()?, self.bump()?].iter().collect();
                char::from(u8::from_str_radix(&hex, 16).map_err(|e| format!("line {line}: {e}"))?)
            }
            'u' => {
                let mut hex = String::new();
                self.bump()?; // {
                loop {
                    match self.bump()? {
                        '}' => break,
                        '_' => {}
                        c => hex.push(c),
                    }
                }
                u32::from_str_radix(&hex, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or_else(|| format!("line {line}: bad escape \\u{{{hex}}}"))?
            }
            '\n' => {
                while self
                    .peek(0)
                    .is_some_and(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))
                {
                    self.bump()?;
                }
                return Ok(None);
            }
            c => return Err(format!("line {line}: unknown escape \\{c}")),
        };
        Ok(Some(c))
    }

    /// A char literal, skipped, or the `'` of a lifetime or a label, whose name comes next.
    fn quote(&mut self) -> Result<()> {
        self.bump()?;
        if self.peek(0) == Some('\\') {
            self.at += 2;
            while self.bump()? != '\'' {}
        } else if self.peek(1) == Some('\'') {
            self.at += 2;
        }
        Ok(())
    }
}

/// A folder under the system's temporary one, deleted when dropped. Not under the target's:
/// a target folder inside `rust/` with another name than `target` would put the scratch trees
/// where the real-tree test reads.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Result<Self> {
        let folder = format!("airos-tui-catalog-{}-{name}", std::process::id());
        let root = std::env::temp_dir().join(folder);
        let _ = fs::remove_dir_all(&root);
        at(&root, fs::create_dir_all(&root))?;
        Ok(Scratch(root))
    }

    fn write(&self, file: &str, text: &str) -> Result<()> {
        let path = self.0.join(file);
        if let Some(folder) = path.parent() {
            at(folder, fs::create_dir_all(folder))?;
        }
        at(&path, fs::write(&path, text))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn catalog(entries: &[(&str, &str)]) -> Catalog {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// The texts of the msgids under `root` with no entry in `catalog`.
fn unknown_texts(root: &Path, catalog: &Catalog) -> Result<Vec<String>> {
    let unknown = unknown_msgids(root, catalog)?;
    Ok(unknown.into_iter().map(|msgid| msgid.text).collect())
}

#[test]
fn every_msgid_literal_of_the_rust_code_has_a_spanish_entry() -> Result<()> {
    let root = rust_dir();
    let catalog = read_catalog(&root.join(CATALOG))?;
    assert!(
        !scan(&root)?.is_empty(),
        "no msgid literal found under {}: the lexer reads nothing",
        root.display()
    );
    let unknown: Vec<String> = unknown_msgids(&root, &catalog)?
        .iter()
        .map(|msgid| format!("rust/{}:{}: {:?}", msgid.file, msgid.line, msgid.text))
        .collect();
    assert!(
        unknown.is_empty(),
        "msgids with no Spanish entry in rust/{CATALOG}:\n{}",
        unknown.join("\n")
    );
    Ok(())
}

#[test]
fn the_rust_catalog_keeps_every_python_entry() -> Result<()> {
    let root = rust_dir();
    let python = read_catalog(&root.join("../airos_tui/locales/es.json"))?;
    let rust = read_catalog(&root.join(CATALOG))?;
    let wrong = out_of_step(&python, &rust);
    assert!(
        wrong.is_empty(),
        "rust/{CATALOG} is out of step with airos_tui/locales/es.json:\n{}",
        wrong.join("\n")
    );
    Ok(())
}

/// E02-REQ-04 and 04.1. A manifest takes the crate when a line of it that is no comment names it.
#[test]
fn one_crate_holds_the_catalog_and_only_the_product_crates_take_it() -> Result<()> {
    let root = rust_dir();
    let catalogs = files(&root, |file| file.ends_with("es.json"))?;
    assert_eq!(catalogs, [Path::new(CATALOG)]);
    let text = at(&root, fs::read_to_string(root.join(CATALOG)))?;
    assert!(
        text == airos_tui_catalog::ES,
        "the crate gives another text"
    );

    let mut takers = Vec::new();
    for manifest in files(&root, |file| file.ends_with("Cargo.toml"))? {
        let path = root.join(&manifest);
        let text = at(&path, fs::read_to_string(&path))?;
        if (text.lines().map(str::trim_start))
            .any(|line| !line.starts_with('#') && line.contains("airos-tui-catalog"))
        {
            takers.push(manifest);
        }
    }
    let expected = [
        "airos-tui/Cargo.toml",
        "crates/airos-tui-catalog/Cargo.toml", // (its own name)
        "crates/airos-tui-sim/Cargo.toml",
    ];
    assert_eq!(takers, expected.map(PathBuf::from));
    Ok(())
}

#[test]
fn a_msgid_with_no_spanish_entry_is_reported() -> Result<()> {
    let scratch = Scratch::new("reported")?;
    scratch.write(
        "units/sim-x/src/port/web.rs",
        r##"fn f<'a>(x: &'a str) -> String {
    tr("No such msgid", &[])
}
fn g() { n_ ( /* a comment */ r#"No such "raw" msgid"#); }
fn h() { let _ = catalog::tr(
    "No such \
     continued\u{2026} msgid\x21", &[("x", Arg::Str("y"))]); }
fn i() { tr(concat!("No such ", "pieced ",
    "msgid"), &[]); n_(concat!("No such msgid ", "with a comma",)); tr(concat!("x", NAME), &[]); }
"##,
    )?;
    scratch.write(
        "airos-tui/src/lib.rs",
        "fn f() { tr(\"options\", &[]); tr(\"No such msgid\", &[]); }",
    )?;
    let known = catalog(&[("options", "opciones")]);
    let msgid = |file: &str, line, text: &str| Msgid {
        file: file.into(),
        line,
        text: text.into(),
    };
    assert_eq!(
        unknown_msgids(&scratch.0, &known)?,
        [
            msgid("airos-tui/src/lib.rs", 1, "No such msgid"),
            msgid("units/sim-x/src/port/web.rs", 2, "No such msgid"),
            msgid("units/sim-x/src/port/web.rs", 4, "No such \"raw\" msgid"),
            msgid(
                "units/sim-x/src/port/web.rs",
                6,
                "No such continued\u{2026} msgid!"
            ),
            msgid("units/sim-x/src/port/web.rs", 8, "No such pieced msgid"),
            msgid(
                "units/sim-x/src/port/web.rs",
                9,
                "No such msgid with a comma"
            ),
        ]
    );
    Ok(())
}

#[test]
fn escapes_decode_to_the_msgid_they_spell() -> Result<()> {
    let scratch = Scratch::new("escapes")?;
    scratch.write(
        "crates/sim/src/web.rs",
        r#"fn f() {
    tr("Querying the device\u{2026}", &[]);
    n_("op\x74ions");
    tr("a\ttab, a \"quote\", a \\ and a\nnewline", &[]);
    tr("one \
        line", &[]);
}"#,
    )?;
    let known = catalog(&[
        ("Querying the device…", "Consultando el equipo…"),
        ("options", "opciones"),
        ("a\ttab, a \"quote\", a \\ and a\nnewline", "x"),
        ("one line", "una línea"),
    ]);
    assert_eq!(scan(&scratch.0)?.len(), 4);
    assert_eq!(unknown_texts(&scratch.0, &known)?, Vec::<String>::new());
    Ok(())
}

#[test]
fn calls_inside_comments_strings_and_chars_are_not_calls() -> Result<()> {
    let scratch = Scratch::new("skipped")?;
    scratch.write(
        "crates/sim/src/web.rs",
        r###"// tr("No such msgid 1")
/* n_("No such msgid 2") /* nested */ tr("No such msgid 3") */
/// tr("No such msgid 4")
//! n_("No such msgid 5")
fn f<'a>(name: &'a str) -> &'a str {
    let s = "tr(\"No such msgid 6\")";
    let r = r#"n_("No such msgid 7")"#;
    let b = b"tr(\"No such msgid 8\")";
    let rb = br##"n_("No such msgid 9")"##;
    let c = c"tr(\"No such msgid 10\")";
    let quote = '"'; let open = '('; let escaped = '\''; let unicode = '\u{2026}';
    let byte = b'"';
    tr2("No such msgid 11"); str("No such msgid 12"); xn_("No such msgid 13");
    tr!("No such msgid 14");
    tr(name, "No such msgid 15");
    let r#tr = 1;
    'outer: loop { break 'outer; }
    n_("No such msgid 16")
}"###,
    )?;
    assert_eq!(
        unknown_texts(&scratch.0, &Catalog::new())?,
        ["No such msgid 16"]
    );
    Ok(())
}

#[test]
fn target_folders_and_generated_bindings_are_skipped() -> Result<()> {
    let scratch = Scratch::new("generated")?;
    let call = "fn f() { tr(\"No such msgid\", &[]); }";
    for file in [
        "target/debug/build/x/out/lib.rs",
        "units/sim-x/target/debug/x.rs",
        "units/sim-x/src/lib.rs",
        "units/sim-x/src/js.rs",
        "units/sim-x/src/pyconv.rs",
        "units/sim-x/src/pynum.rs",
        // read
        "airos-tui/src/lib.rs",
        "crates/sim/src/js.rs",
        "units/sim-x/src/port/lib.rs",
        "units/sim-x/tests/pyconv.rs",
        "units/sim-x/build.rs",
    ] {
        scratch.write(file, call)?;
    }
    scratch.write("units/sim-x/src/port.txt", call)?;
    let files: Vec<String> = unknown_msgids(&scratch.0, &Catalog::new())?
        .into_iter()
        .map(|msgid| msgid.file)
        .collect();
    assert_eq!(
        files,
        [
            "airos-tui/src/lib.rs",
            "crates/sim/src/js.rs",
            "units/sim-x/build.rs",
            "units/sim-x/src/port/lib.rs",
            "units/sim-x/tests/pyconv.rs",
        ]
    );
    Ok(())
}

#[test]
fn a_python_entry_missing_or_changed_in_the_rust_copy_is_reported() -> Result<()> {
    let scratch = Scratch::new("step")?;
    scratch.write(
        "python.json",
        r#"{"options": "opciones", "usage: ": "uso: ", "ñ {x!r}": "ñ {x!r}"}"#,
    )?;
    scratch.write(
        "rust.json",
        r#"{"options": "opciones ", "ñ {x!r}": "ñ {x!r}", "Rust only": "Sólo de Rust"}"#,
    )?;
    let python = read_catalog(&scratch.0.join("python.json"))?;
    let rust = read_catalog(&scratch.0.join("rust.json"))?;
    assert_eq!(
        out_of_step(&python, &rust),
        [
            "changed: \"options\": \"opciones\" in Python, \"opciones \" in Rust",
            "missing: \"usage: \"",
        ]
    );
    assert_eq!(out_of_step(&rust, &rust), Vec::<String>::new());
    assert_eq!(out_of_step(&Catalog::new(), &rust), Vec::<String>::new());
    Ok(())
}
