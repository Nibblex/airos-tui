//! How the crates of the workspace are put together, read from their sources. In each, the modules
//! import each other with no circle, its root and its subfolders included (E02-REQ-79; E01-REQ-64;
//! E03-REQ-01, 02); nothing but the simulator's command line imports the command line's modules
//! (E01-REQ-64.1); and no comment names Python's code by a line number, which moves (E01-REQ-70).
//! In the crates of the program, AD-47's rules hold too: no file of `src/` has more than 600 lines,
//! each root denies clippy's `too_many_lines`, and the modules of `ui/` use no antenna client
//! (E03-REQ-01.1, 03, 06). What draws the screen stays in its place: no terminal of ratatui's own,
//! the one panic hook in `airos-tui-io`'s `panic.rs`, no print in `ui/`, the colors in `ui/theme.rs`
//! and the symbols in `ui/glyphs.rs` (E03-REQ-68, 70, 71, 73, 74.1). Nothing in `airos-tui` has what
//! asks an antenna, which is the session's thread's alone (E03-REQ-85). The interface and what it is
//! drawn with know nothing of the sections that stand on them. Only the command line stops at
//! Ctrl+C (E03-REQ-14.1). And no program links the crate of the tests' helpers (E02-REQ-81.1).
//!
//! The tests below plant each fault in a copy of the sources, in memory, to see that it is found.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use common::{Result, at, files, rust_dir};
use regex::Regex;

/// A crate's root, `lib.rs`, among its modules.
const ROOT: &str = "lib";
/// The modules of the simulator's command line: no other may import them, so neither the device nor
/// the webs do.
const COMMAND_LINE: [&str; 2] = ["argparse", "cli"];
/// The crate of the tests' helpers.
const TESTING: &str = "airos-tui-testing";
/// The crates of the program, which AD-47's rules hold for, by their folders. The simulator keeps
/// E01's rules.
const ORDERED: [&str; 3] = ["airos-tui", "crates/airos-tui-io", "crates/airos-tui-flows"];
/// The most lines of a file of `src/` in those crates (AD-47).
const LONGEST: usize = 600;
/// The interface's folder of `airos-tui` (AD-47).
const UI: &str = "ui";
/// Its real sections, and the folders of what they stand on, whose modules import none of them.
const SECTIONS: &str = "sections";
const UNDER_THE_SECTIONS: [&str; 2] = ["app", UI];
/// The antenna's client, of which the modules of `ui/` use only some (AD-47).
const CLIENT: &str = "airos_tui_io";
/// The antenna's client by its type, and the crate of the flows, which only the session's thread runs
/// (E03-REQ-85).
const ANTENNA: &str = "AirOS";
const FLOWS: &str = "airos_tui_flows";
/// What of ratatui would make a terminal of its own, which installs its own panic hook (AD-53), or
/// hide it from this test: `ratatui::init` and its kin; `DefaultTerminal` is read by itself.
const RATATUI_TERMINAL: [&str; 9] = [
    "init",
    "try_init",
    "init_with_options",
    "try_init_with_options",
    "run",
    "restore",
    "try_restore",
    "*",
    "self",
];
/// The one panic hook's place (AD-18, E03-REQ-70): its crate and its file.
const HOOK: (&str, &str) = ("crates/airos-tui-io", "panic.rs");
/// What a module of `ui/` may not print with, as the terminal is the screen's (E03-REQ-71).
const PRINTS: [&str; 5] = ["print", "println", "eprint", "eprintln", "dbg"];
/// Where the colors are (E03-REQ-73), and `Stylize`'s methods that give one.
const THEME: &str = "ui/theme.rs";
const COLOR_METHODS: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "gray",
    "dark_gray",
    "light_red",
    "light_green",
    "light_yellow",
    "light_blue",
    "light_magenta",
    "light_cyan",
    "white",
];
/// Where the symbols are (E03-REQ-74.1), and what of ratatui gives a set of them.
const GLYPHS: &str = "ui/glyphs.rs";
const SETS: [&str; 5] = [
    "symbols",
    "border_set",
    "BorderType",
    "highlight_symbol",
    "divider",
];

/// The folders of the workspace's members, as `rust/Cargo.toml` lists them: each by its path, or
/// all those of a folder (`crates/*`).
fn members() -> Result<Vec<String>> {
    static MEMBERS: Pattern = LazyLock::new(|| compiled(r"(?m)^members = \[([^\]]*)\]"));
    let root = rust_dir();
    let manifest = at(&root, fs::read_to_string(root.join("Cargo.toml")))?;
    let list = MEMBERS.as_ref().map_err(Clone::clone)?.captures(&manifest);
    let list = list.ok_or("rust/Cargo.toml has no list of members")?;
    let mut out = Vec::new();
    for member in list[1].split(',').map(|m| m.trim().trim_matches('"')) {
        let Some(folder) = member.strip_suffix("/*") else {
            out.extend(Some(member.to_owned()).filter(|member| !member.is_empty()));
            continue;
        };
        for entry in at(&root, fs::read_dir(root.join(folder)))? {
            let name = at(&root, entry)?.file_name();
            out.push(format!("{folder}/{}", name.to_string_lossy()));
        }
    }
    out.sort();
    Ok(out)
}

/// A crate's sources: each file of its `src/`, by its path there (`airos/login.rs`).
type Sources = BTreeMap<String, String>;

fn sources(src: &Path) -> Result<Sources> {
    let mut out = Sources::new();
    for file in files(src, |file| file.extension().is_some_and(|e| e == "rs"))? {
        let text = at(&file, fs::read_to_string(src.join(&file)))?;
        let parts: Vec<_> = file.iter().map(|part| part.to_string_lossy()).collect();
        out.insert(parts.join("/"), text);
    }
    Ok(out)
}

/// Whether the file at `path` is a binary's: a crate of its own, with no module.
fn is_binary(path: &str) -> bool {
    path == "main.rs" || path.starts_with("bin/")
}

/// A crate's modules and its root, each by its name and with its source.
type Modules = BTreeMap<String, String>;

/// Those of the library in `sources`. Each file is a module named by its path, but `mod.rs`, which is
/// its folder's: `airos/login.rs` is `airos/login`, and `airos/mod.rs` is `airos`. A binary is a
/// crate of its own, with no module.
fn modules(sources: &Sources) -> Result<Modules> {
    let mut out = Modules::new();
    let mut files: BTreeMap<&str, &str> = BTreeMap::new();
    for (path, text) in sources {
        if is_binary(path) {
            let tokens = tokens(text)?;
            if tokens.windows(3).any(|t| t[0] == "mod" && t[2] == ";") {
                return Err(format!("{path}: a binary with modules"));
            }
            continue;
        }
        let name = path.strip_suffix(".rs").ok_or(path)?;
        let name = name.strip_suffix("/mod").unwrap_or(name);
        if name == "mod" {
            return Err(format!("{path}: the module of no folder"));
        }
        if let Some(other) = files.insert(name, path) {
            return Err(format!(
                "{name}: {other} and {path}, two files of one module"
            ));
        }
        out.insert(name.to_owned(), text.clone());
    }
    Ok(out)
}

/// A regex, compiled once, or why it does not compile.
type Pattern = LazyLock<Result<Regex>>;

fn compiled(pattern: &str) -> Result<Regex> {
    Regex::new(pattern).map_err(|e| e.to_string())
}

/// A comment, a literal or a lifetime; or, as a group, a word, `::` or another mark.
static TOKEN: Pattern = LazyLock::new(|| {
    let literal = r##"b?r"[^"]*"|b?r#".*?"#|b?"(?:[^"\\]|\\.)*"|b?'(?:[^'\\]|\\[^']+|\\')'|'\w+"##;
    compiled(&format!(r"(?s)//[^\n]*|/\*.*?\*/|{literal}|(\w+|::|\S)"))
});

fn tokens(source: &str) -> Result<Vec<&str>> {
    let token = TOKEN.as_ref().map_err(Clone::clone)?;
    let words = token.captures_iter(source);
    Ok(words
        .filter_map(|found| Some(found.get(1)?.as_str()))
        .collect())
}

/// Whether a token is a word: a name, a keyword or a number.
fn is_word(token: &str) -> bool {
    token
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// A path, by its words, and the name that `as` gives it, if any (`a::b as c`).
type Expanded<'a> = (Vec<&'a str>, Option<&'a str>);

/// The paths that start at `tokens[*i]`, past which it moves `i`: one, or one for each that a group
/// holds, each with what goes before the group (`a::{b, c::{d, self}}` gives `a::b`, `a::c::d` and
/// `a::c::self`). A path ends where neither a name nor `::` follows. In a `use` (`in_use`), `as`
/// names it: `a::b as c` is `a::b`, named `c`. Elsewhere `as` is a cast or a qualified path's trait
/// (`<a::B as c::D>`): the path ends before it, and what follows is another.
fn expand<'a>(
    tokens: &[&'a str],
    i: &mut usize,
    mut path: Vec<&'a str>,
    in_use: bool,
) -> Vec<Expanded<'a>> {
    let at = |i: usize| tokens.get(i).copied().unwrap_or_default();
    loop {
        match at(*i) {
            "{" => {
                *i += 1;
                let mut out = Vec::new();
                while !matches!(at(*i), "}" | "") {
                    let from = *i;
                    let found = expand(tokens, i, path.clone(), in_use);
                    if *i == from {
                        *i += 1; // (a comma, or what is no path)
                    } else {
                        out.extend(found);
                    }
                }
                *i += 1;
                return out;
            }
            "::" if path.is_empty() => path.push("::"), // (another crate's)
            "*" => {
                path.push("*");
                *i += 1;
                return vec![(path, None)];
            }
            word if is_word(word) => {
                path.push(word);
                if at(*i + 1) != "::" {
                    let alias = (in_use && at(*i + 1) == "as").then(|| at(*i + 2));
                    *i += if alias.is_some() { 3 } else { 1 };
                    return vec![(path, alias)];
                }
                *i += 1;
            }
            _ => return vec![(path, None)],
        }
        *i += 1;
    }
}

/// A path that a source writes.
struct Written<'a> {
    words: Vec<&'a str>,
    /// The name that `as` gives it.
    alias: Option<&'a str>,
    /// Whether a `use` takes it.
    in_use: bool,
    /// How many inline modules it is in.
    inside: usize,
}

/// The paths that a source writes that may name a module of its crate: what a `use` takes, and each
/// path that starts with `crate`, `super`, or a name and `::`.
fn written(source: &str) -> Result<Vec<Written<'_>>> {
    let tokens = tokens(source)?;
    let at = |i: usize| tokens.get(i).copied().unwrap_or_default();
    let mut out = Vec::new();
    // the braces that are open, and how many were when each module inside this one began
    let (mut open, mut inside) = (0, Vec::new());
    let mut i = 0;
    while i < tokens.len() {
        let mut from = None;
        match at(i) {
            "{" => {
                if i >= 2 && at(i - 2) == "mod" {
                    inside.push(open);
                }
                open += 1;
            }
            "}" => {
                open -= 1;
                if inside.last() == Some(&open) {
                    inside.pop();
                }
            }
            _ if i > 0 && at(i - 1) == "::" => {} // (the middle of a path)
            "use" => from = Some(i + 1),
            "crate" | "super" if at(i + 1) == ")" => {} // (a visibility)
            "crate" | "super" => from = Some(i),
            word if is_word(word) && at(i + 1) == "::" => from = Some(i),
            _ => {}
        }
        let Some(mut next) = from else {
            i += 1;
            continue;
        };
        let in_use = at(i) == "use";
        let paths = expand(&tokens, &mut next, Vec::new(), in_use);
        out.extend(paths.into_iter().map(|(words, alias)| Written {
            words,
            alias,
            in_use,
            inside: inside.len(),
        }));
        i = next.max(i + 1);
    }
    Ok(out)
}

/// The module that holds `module`: its folder's, or the root.
fn parent(module: &str) -> Option<&str> {
    if module == ROOT {
        return None;
    }
    Some(module.rsplit_once('/').map_or(ROOT, |(folder, _)| folder))
}

/// The module `word` of `module`, if it has one.
fn child(modules: &Modules, module: &str, word: &str) -> Option<String> {
    let path = if module == ROOT {
        word.to_owned()
    } else {
        format!("{module}/{word}")
    };
    (path != ROOT && modules.contains_key(&path)).then_some(path)
}

/// Whether `module` has modules of its own.
fn has_children(modules: &Modules, module: &str) -> bool {
    modules.keys().any(|other| parent(other) == Some(module))
}

/// The deepest module that `path` goes through from `base`, and the word after it there.
fn deepest<'a>(modules: &Modules, base: &str, path: &[&'a str]) -> (String, Option<&'a str>) {
    let mut module = base.to_owned();
    for word in path {
        match child(modules, &module, word) {
            Some(deeper) => module = deeper,
            None => return (module, Some(word)),
        }
    }
    (module, None)
}

/// The modules that the names of a file stand for, which its `use`s bind: a name may stand for more
/// than one, each bound in another inline module.
type Bound = BTreeMap<String, BTreeSet<String>>;

/// Where a path that the module `name` writes goes: from each module where it starts, the deepest
/// that it goes through, and the word after it there. `crate` starts at the root; each `super`, past
/// the inline modules that the path is in, one module up; `self` outside them, or a name of one of
/// `name`'s modules, at `name`; and a name that `bound` has, at each of its modules. Any other path
/// is another crate's, or an inline module's, and goes nowhere. Outside a `use`, the last word names
/// an item (a function, a type, a constant, a macro), never a module: the path does not go into it.
fn reached<'a>(
    name: &str,
    path: &Written<'a>,
    modules: &Modules,
    bound: &Bound,
) -> Result<Vec<(String, Option<&'a str>)>> {
    let not_read = |what: &str| Err(format!("{name}: {what}: not read"));
    let (words, inside) = (path.words.as_slice(), path.inside);
    let ups = words.iter().take_while(|word| **word == "super").count();
    let (bases, rest) = match words {
        ["crate"] => return not_read("crate"),
        ["super", ..] if ups == words.len() => return not_read("super"),
        ["crate", rest @ ..] => (vec![ROOT.to_owned()], rest),
        ["super", ..] if ups < inside => return Ok(Vec::new()),
        ["super", ..] => {
            let mut base = name;
            for _ in inside..ups {
                base = parent(base).ok_or_else(|| format!("{name}: super past the root"))?;
            }
            (vec![base.to_owned()], &words[ups..])
        }
        ["self", ..] if inside > 0 => return Ok(Vec::new()),
        ["self", rest @ ..] => (vec![name.to_owned()], rest),
        [first, ..] if child(modules, name, first).is_some() => (vec![name.to_owned()], words),
        [first, rest @ ..] => match bound.get(*first) {
            Some(bases) => (bases.iter().cloned().collect(), rest),
            None => return Ok(Vec::new()),
        },
        [] => return Ok(Vec::new()),
    };
    let rest = match rest.split_last() {
        Some((_item, walked)) if !path.in_use => walked,
        _ => rest,
    };
    Ok(bases
        .iter()
        .map(|base| deepest(modules, base, rest))
        .collect())
}

/// What the `use`s of a file, of the module `name`, bind: a path that ends at a module binds it, in
/// the whole file (a `use` has no order, and one in an inline module counts too: more edges, never
/// fewer), to its last word, to its `as` name, or, for `…::{self}`, to the module's own name. `as _`
/// binds nothing. A `use` may start with a name that another binds.
fn bound(name: &str, paths: &[Written<'_>], modules: &Modules) -> Result<Bound> {
    let mut out = Bound::new();
    let count = |bound: &Bound| bound.values().map(BTreeSet::len).sum::<usize>();
    loop {
        let mut found = Vec::new();
        for path in paths.iter().filter(|path| path.in_use) {
            let last = path.words.last().copied().unwrap_or_default();
            for (module, next) in reached(name, path, modules, &out)? {
                let own = module.rsplit('/').next().unwrap_or_default().to_owned();
                let named = match next {
                    None => last.to_owned(),
                    Some("self") => own,
                    Some(_) => continue,
                };
                let named = path.alias.map_or(named, str::to_owned);
                if named != "_" {
                    found.push((named, module));
                }
            }
        }
        let before = count(&out);
        for (named, module) in found {
            out.entry(named).or_default().insert(module);
        }
        if count(&out) == before {
            return Ok(out);
        }
    }
}

/// The modules that a path names, written in the module `name`: the deepest that it goes through. A
/// `*` of another module, one with modules of its own, would bring their names in unbound and hide
/// the paths that start with them: it is not read. A `self` hides none, as `bound` binds its module.
fn resolved(
    name: &str,
    path: &Written<'_>,
    modules: &Modules,
    bound: &Bound,
) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for (module, next) in reached(name, path, modules, bound)? {
        if next == Some("*") && module != name && has_children(modules, &module) {
            return Err(format!("{name}: * of {module}: not read"));
        }
        out.push(module);
    }
    Ok(out)
}

/// The modules that `source`, the one called `name`, imports: what it takes from the crate goes to
/// the deepest module that its path goes through, the root's when it is none of theirs.
fn imported_by(name: &str, source: &str, modules: &Modules) -> Result<BTreeSet<String>> {
    let paths = written(source).map_err(|e| format!("{name}: {e}"))?;
    let bound = bound(name, &paths, modules)?;
    let mut out = BTreeSet::new();
    for path in &paths {
        out.extend(resolved(name, path, modules, &bound)?);
    }
    out.remove(name);
    Ok(out)
}

/// What each module imports, but itself.
type Graph = BTreeMap<String, BTreeSet<String>>;

fn graph(modules: &Modules) -> Result<Graph> {
    let imports = |(name, source): (&String, &String)| {
        Ok((name.clone(), imported_by(name, source, modules)?))
    };
    modules.iter().map(imports).collect()
}

/// A module of `left` that `module` imports.
fn imported<'a>(graph: &Graph, module: &str, left: &BTreeSet<&'a str>) -> Option<&'a str> {
    let imports = graph.get(module)?;
    left.iter().copied().find(|name| imports.contains(*name))
}

/// A circle of modules, each of which imports the next and the last one the first, if there is any.
fn circle(graph: &Graph) -> Option<Vec<&str>> {
    let mut left: BTreeSet<&str> = graph.keys().map(String::as_str).collect();
    // a module that imports none of those left is in no circle of theirs
    loop {
        let before = left.clone();
        left.retain(|module| imported(graph, module, &before).is_some());
        if left.len() == before.len() {
            break;
        }
    }
    let mut walk = vec![*left.first()?];
    loop {
        let next = imported(graph, walk.last()?, &left)?;
        if let Some(at) = walk.iter().position(|module| *module == next) {
            return Some(walk.split_off(at));
        }
        walk.push(next);
    }
}

/// What is wrong with how the modules import each other. `command_line` has those that no other may
/// import.
fn problems(graph: &Graph, command_line: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let own = |name: &String| command_line.contains(&name.as_str());
    for (name, imports) in graph {
        for import in imports.iter().filter(|import| own(import) && !own(name)) {
            out.push(format!("{name} imports {import}, of the command line"));
        }
    }
    if let Some(circle) = circle(graph) {
        out.push(format!(
            "a circle: {} -> {}",
            circle.join(" -> "),
            circle[0]
        ));
    }
    out
}

/// The places of a text that name Python's code by its line: a file or a mark, `:` and a number.
fn python_lines(text: &str) -> Result<Vec<&str>> {
    static LINE: Pattern = LazyLock::new(|| compiled(r"(?m)^.*(?:\.py|`):\d.*$"));
    let line = LINE.as_ref().map_err(Clone::clone)?;
    Ok(line.find_iter(text).map(|m| m.as_str().trim()).collect())
}

/// The lines of a manifest that name the crate of the tests' helpers, in a table of
/// dev-dependencies and anywhere else, but for its own name.
fn named(manifest: &str) -> (Vec<&str>, Vec<&str>) {
    let mut is_dev = false;
    let lines = manifest.lines().map(str::trim).filter(|line| {
        !line.starts_with('#') && *line != format!("name = \"{TESTING}\"") && !line.is_empty()
    });
    let (mut dev, mut others) = (Vec::new(), Vec::new());
    for line in lines {
        if line.starts_with('[') {
            let table = line.trim_matches(['[', ']']);
            let table = table.strip_suffix(TESTING).unwrap_or(table);
            is_dev = table.trim_end_matches('.').ends_with("dev-dependencies");
        }
        if line.contains(TESTING) {
            if is_dev { &mut dev } else { &mut others }.push(line);
        }
    }
    (dev, others)
}

/// What a source uses of those `parts` of a crate; and what would hide them, a `*` or a `self` of it,
/// or the crate whole, by its name or by another.
fn parts_in(tokens: &[&str], of: &str, parts: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (i, _) in tokens.iter().enumerate().filter(|(_, token)| **token == of) {
        let mut at = i;
        // (as in a `use`: what `as` names is not read here, and each path of the crate is read
        // from its own first word)
        for (path, _) in expand(tokens, &mut at, Vec::new(), true) {
            match path.get(1) {
                Some(part) if parts.contains(part) || ["*", "self"].contains(part) => {
                    out.insert(format!("{of}::{part}"));
                }
                None => {
                    out.insert(format!("{of} whole"));
                }
                Some(_) => {}
            }
        }
    }
    out
}

/// What a source uses of the antenna's client, which no module of `ui/` may (AD-47):
/// `airos_tui_io::airos`, `airos_tui_io::http` and `DeviceLimits`.
fn client_in(source: &str) -> Result<BTreeSet<String>> {
    let tokens = tokens(source)?;
    let mut out = parts_in(&tokens, CLIENT, &["airos", "http"]);
    let limits = tokens.iter().find(|token| **token == "DeviceLimits");
    out.extend(limits.map(|limits| (*limits).to_owned()));
    Ok(out)
}

/// What the sources of `airos-tui` have that asks an antenna, each by its file (E03-REQ-85): the client
/// `AirOS`, which is not the error `Error::AirOS`; `airos_tui_io::http`; and the flows' `Session`.
fn asking(sources: &Sources) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for (path, source) in sources {
        let tokens = tokens(source).map_err(|e| format!("{path}: {e}"))?;
        let mut found = parts_in(&tokens, CLIENT, &["http"]);
        found.extend(parts_in(&tokens, FLOWS, &["session"]));
        let client = |(i, token): (usize, &&str)| {
            *token == ANTENNA && !tokens[..i].ends_with(&["Error", "::"])
        };
        if tokens.iter().enumerate().any(client) {
            found.insert(ANTENNA.to_owned());
        }
        out.extend(found.into_iter().map(|what| format!("{path} uses {what}")));
    }
    Ok(out)
}

/// What breaks AD-47's rules in a crate of the program, but for a circle: a file of `src/` of more
/// than `LONGEST` lines, and what a module of `ui/` uses of the client.
fn unordered(sources: &Sources, modules: &Modules) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for (path, text) in sources {
        let lines = text.lines().count();
        if lines > LONGEST {
            out.push(format!("{path}: {lines} lines"));
        }
    }
    let of_ui = |name: &String| name == UI || name.starts_with(&format!("{UI}/"));
    for (name, source) in modules.iter().filter(|(name, _)| of_ui(name)) {
        let used = client_in(source).map_err(|e| format!("{name}: {e}"))?;
        out.extend(used.into_iter().map(|what| format!("{name} uses {what}")));
    }
    Ok(out)
}

/// What `source`, the file at `path` of `member`, has out of the place that AD-53 and AD-54 give it:
/// a terminal of ratatui's own anywhere; a panic hook out of `HOOK`; a print in `ui/`; a color out of
/// `THEME`; a set of symbols out of `GLYPHS`.
fn out_of_place(member: &str, path: &str, source: &str) -> Result<BTreeSet<String>> {
    let tokens = tokens(source)?;
    let at = |i: usize| tokens.get(i).copied().unwrap_or_default();
    let mut out = BTreeSet::new();
    for (i, token) in tokens.iter().copied().enumerate() {
        let (before, next) = (i.checked_sub(1).map_or("", at), at(i + 1));
        let color = token.strip_prefix("on_").unwrap_or(token);
        let color_method = before == "." && next == "(" && COLOR_METHODS.contains(&color);
        match token {
            "ratatui" => {
                let mut from = i;
                for (words, alias) in expand(&tokens, &mut from, Vec::new(), true) {
                    match (words.get(1), alias) {
                        (Some(part), _) if RATATUI_TERMINAL.contains(part) => {
                            out.insert(format!("ratatui::{part}"));
                        }
                        (None, Some(alias)) => {
                            out.insert(format!("ratatui as {alias}"));
                        }
                        _ => {}
                    }
                }
            }
            "DefaultTerminal" => {
                out.insert(token.to_owned());
            }
            "set_hook" | "take_hook" if (member, path) != HOOK => {
                out.insert(token.to_owned());
            }
            _ if PRINTS.contains(&token) && next == "!" && path.starts_with("ui/") => {
                out.insert(format!("{token}!"));
            }
            "Color" if path != THEME => {
                out.insert(token.to_owned());
            }
            _ if color_method && path != THEME => {
                out.insert(format!(".{token}()"));
            }
            _ if SETS.contains(&token) && path != GLYPHS => {
                out.insert(token.to_owned());
            }
            _ => {}
        }
    }
    Ok(out)
}

/// What the sources of `member` have out of their place, each named by its file.
fn misplaced(member: &str, sources: &Sources) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for (path, source) in sources {
        let found = out_of_place(member, path, source).map_err(|e| format!("{path}: {e}"))?;
        out.extend(found.into_iter().map(|what| format!("{path} has {what}")));
    }
    Ok(out)
}

/// Whether `module` is that folder's, or in it.
fn is_of(module: &str, folder: &str) -> bool {
    let rest = module.strip_prefix(folder);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The modules under the real sections that import one of them.
fn knows_the_sections(graph: &Graph) -> Vec<String> {
    let mut out = Vec::new();
    for (module, imports) in graph {
        if !UNDER_THE_SECTIONS.iter().any(|under| is_of(module, under)) {
            continue;
        }
        let sections = imports.iter().filter(|name| is_of(name, SECTIONS));
        out.extend(sections.map(|section| format!("{module} imports {section}, a section")));
    }
    out
}

/// What is wrong with a crate's sources: how its modules import each other and, in a crate of the
/// program (`ordered`), AD-47's rules. `command_line` has the modules that no other may import.
fn wrong(sources: &Sources, ordered: bool, command_line: &[&str]) -> Result<Vec<String>> {
    let modules = modules(sources)?;
    let graph = graph(&modules)?;
    let mut out = problems(&graph, command_line);
    if ordered {
        out.extend(knows_the_sections(&graph));
        out.extend(unordered(sources, &modules)?);
    }
    Ok(out)
}

/// Whether a crate's root denies clippy's `too_many_lines` in all of it: a `deny` or a `forbid` that
/// names it among the file's leading inner attributes, those before its first item, which Rust asks
/// of a crate's; not an inline module's.
fn denies_long_functions(source: &str) -> Result<bool> {
    let tokens = tokens(source)?;
    let mut at = 0;
    while let ["#", "!", "[", ..] = tokens.get(at..).unwrap_or_default() {
        // (to the `]` that closes it)
        let mut depth = 0_usize;
        let end = tokens.iter().skip(at + 2).position(|token| {
            match *token {
                "[" => depth += 1,
                "]" => depth -= 1,
                _ => {}
            }
            depth == 0
        });
        let end = end.ok_or("an attribute with no end")? + at + 2;
        let lints = match tokens.get(at + 3..end).unwrap_or_default() {
            ["deny" | "forbid", "(", lints @ ..] => lints,
            _ => &[],
        };
        if lints
            .windows(3)
            .any(|lint| lint == ["clippy", "::", "too_many_lines"])
        {
            return Ok(true);
        }
        at = end + 1;
    }
    Ok(false)
}

fn source_of(member: &str) -> std::path::PathBuf {
    rust_dir().join(member).join("src")
}

/// E03-REQ-01.2 and 04, too: AD-47's rules hold for the crates of the program that there are, and
/// the simulator keeps E01's, with files of more than 600 lines.
#[test]
fn no_crate_has_a_circle_and_no_comment_names_a_line() {
    let members = members().unwrap();
    for known in ORDERED.into_iter().chain(["crates/airos-tui-sim"]) {
        assert!(members.iter().any(|m| m == known), "{known}: {members:?}");
    }
    for member in &members {
        let sources = sources(&source_of(member)).unwrap();
        let graph = graph(&modules(&sources).unwrap()).unwrap();
        assert!(graph.contains_key(ROOT), "{member}: {:?}", graph.keys());
        let is_simulator = member == "crates/airos-tui-sim";
        assert!(graph.len() > 20 || !is_simulator, "{:?}", graph.keys());
        let longer = sources.values().any(|text| text.lines().count() > LONGEST);
        assert!(longer || !is_simulator);
        let command_line = if is_simulator { &COMMAND_LINE[..] } else { &[] };
        let ordered = ORDERED.contains(&member.as_str());
        let found = wrong(&sources, ordered, command_line).unwrap();
        assert_eq!(found, [""; 0], "{member}");

        let folder = rust_dir().join(member);
        let is_code = |file: &Path| file.extension().is_some_and(|e| e == "rs" || e == "py");
        for file in files(&folder, is_code).unwrap() {
            let text = fs::read_to_string(folder.join(&file)).unwrap();
            let found = python_lines(&text).unwrap();
            assert!(found.is_empty(), "{member}/{}: {found:?}", file.display());
        }
    }
}

/// A copy of a crate, where a test plants its faults.
struct Copy {
    member: String,
    sources: Sources,
    modules: Modules,
    graph: Graph,
}

impl Copy {
    fn of(member: &str) -> Result<Self> {
        let sources = sources(&source_of(member))?;
        let modules = modules(&sources)?;
        let graph = graph(&modules)?;
        Ok(Self {
            member: member.to_owned(),
            sources,
            modules,
            graph,
        })
    }

    /// The source of one of its files.
    fn source(&self, path: &str) -> Result<&str> {
        let source = self.sources.get(path).ok_or(path)?;
        Ok(source)
    }

    /// It once each of those files has that source.
    fn changed(&self, files: &[(&str, &str)]) -> Sources {
        let mut sources = self.sources.clone();
        for (path, source) in files {
            sources.insert((*path).to_owned(), (*source).to_owned());
        }
        sources
    }

    /// What is wrong with it as a crate of the program once each of those files has that source.
    fn with(&self, files: &[(&str, &str)]) -> Result<Vec<String>> {
        wrong(&self.changed(files), true, &[])
    }

    /// What is out of its place once each of those files has that source.
    fn misplaced(&self, files: &[(&str, &str)]) -> Result<Vec<String>> {
        misplaced(&self.member, &self.changed(files))
    }

    /// What is wrong once each of those lines is added to its module.
    fn planted(&self, lines: &[(&str, &str)]) -> Result<Vec<String>> {
        let mut graph = self.graph.clone();
        for (module, line) in lines {
            let source = self.modules.get(*module).ok_or(*module)?;
            let source = format!("{source}{line}");
            let imports = imported_by(module, &source, &self.modules)?;
            graph.insert((*module).to_owned(), imports);
        }
        Ok(problems(&graph, &COMMAND_LINE))
    }
}

#[test]
fn each_fault_planted_in_a_copy_is_found() {
    let copy = Copy::of("crates/airos-tui-sim").unwrap();
    let planted = |module: &str, line: &str| copy.planted(&[(module, line)]);
    let circle = ["a circle: device -> tools -> device".to_owned()];
    for line in [
        "use crate::tools;",
        "use crate::tools::{self, Elapsed};",
        "use crate::{clock, config::{Cfg, get}, tools::Elapsed};",
        "use {crate::clock, crate::tools};",
        "use super::tools::Elapsed;",
        "fn f<'a>(x: &'a str) -> char { crate::tools::f(x, \"//\", '\"', '\\'', b'{') }",
        "mod tests { mod more { use super::super::super::tools; } }",
        "mod tests { fn f() {} } use super::{clock, tools};",
        "use crate::{self as root}; fn f() { root::tools::f() }",
    ] {
        assert_eq!(planted("device", line).unwrap(), circle, "{line}");
    }
    let long = planted("config", "use crate::server;").unwrap();
    assert!(long.len() == 1, "{long:?}");
    assert!(long[0].starts_with("a circle: config -> server -> "));
    for line in [
        "// use crate::tools;",
        "/* crate::tools */",
        "const X: &str = \"crate::tools\";",
        "const X: &str = r#\"a \" crate::tools\"#;",
        "mod tests { use super::tools; }",
        "mod tests { pub(super) mod more { use super::super::tools; } }",
        "pub(crate) fn tools() {}",
        // (of the root, which names none of its modules)
        "use crate::nothing;",
        "use crate::{self as root};",
    ] {
        assert_eq!(planted("device", line).unwrap(), [""; 0], "{line}");
    }
    assert_eq!(
        planted("web8", "use crate::argparse::Type;").unwrap(),
        ["web8 imports argparse, of the command line"]
    );
    for line in [
        "use crate as root;",
        "use super as root;",
        "use crate::*;",
        "use super::*;",
    ] {
        assert!(planted("device", line).is_err(), "{line}");
    }
    for (file, number) in [("`device.py", "12"), ("(`tools`, `", "423-425`)")] {
        let line = format!("/// {file}:{number}");
        let text = format!("a\n  {line}\nb");
        assert_eq!(python_lines(&text).unwrap(), [line.as_str()]);
    }
    let named = python_lines("`device.py`'s `status`: 3 things, 10:30");
    assert!(named.unwrap().is_empty());
}

/// The root is one more: it names a module, which takes something of the root's.
#[test]
fn a_circle_through_the_root_is_found() {
    let copy = Copy::of("crates/airos-tui-io").unwrap();
    let io = |line: &str| copy.planted(&[(ROOT, line), ("error", "use crate::Trouble;")]);
    let circle = ["a circle: error -> lib -> error".to_owned()];
    for line in [
        "use error::Error;",
        "pub use error;",
        "use {error::Error, std::io};",
        "use crate::error::Error;",
        "use self::error::Error;",
        "fn f() -> error::Error { error::Error::AirOS(String::new()) }",
        "mod tests { use super::error::Error; }",
    ] {
        assert_eq!(io(line).unwrap(), circle, "{line}");
    }
    for line in [
        "",
        "mod error;",
        "// error::Error",
        "use std::{error, io};",
        "fn f(error: i64) -> i64 { std::error::f(error) }",
    ] {
        assert_eq!(io(line).unwrap(), [""; 0], "{line}");
    }
    // (the program's own root names most of its modules)
    let copy = Copy::of("airos-tui").unwrap();
    let found = copy.planted(&[("output", "use crate::reported;")]).unwrap();
    let circle = found.iter().find(|found| found.starts_with("a circle: "));
    let circle = circle.unwrap();
    assert!(circle.contains(" -> output -> lib"), "{circle}");
}

/// E03-REQ-01, 02 and 02.1: a module of a subfolder is named by its path, `mod.rs` is its folder's,
/// and `super` names its parent. In a copy, `airos/mod.rs` names `airos/login` (`parent`), and that
/// one names `airos` (`child`); `airos/read` names nothing.
#[test]
fn a_circle_through_a_subfolder_is_found() {
    let copy = Copy::of("crates/airos-tui-io").unwrap();
    let airos = copy.source("airos/mod.rs").unwrap();
    let moved = |parent: &str, child: &str| {
        let parent = format!("{airos}\n{parent}\n");
        copy.with(&[
            ("airos/mod.rs", parent.as_str()),
            ("airos/login.rs", child),
            ("airos/read.rs", "pub fn status() {}\n"),
        ])
    };
    let circle = ["a circle: airos -> airos/login -> airos".to_owned()];
    for parent in [
        "fn f() { login::f() }",
        "use login::f;",
        "pub use self::login::{f, g as h};",
        "use crate::airos::login::f;",
        "mod tests { use super::login::f; }",
        "pub use login::*;",
    ] {
        assert_eq!(
            moved(parent, "use super::AirOS;").unwrap(),
            circle,
            "{parent}"
        );
    }
    for child in [
        "fn f() -> super::AirOS { todo!() }",
        "use crate::airos::AirOS;",
        "use crate::airos;",
        "mod tests { mod more { use super::super::super::AirOS; } }",
        "use super::{AirOS, read::status};",
        // (a `self` binds its module, which has modules of its own)
        "use super::{self as up}; fn f() { up::read::status() }",
    ] {
        assert_eq!(moved("use login::f;", child).unwrap(), circle, "{child}");
    }
    for (parent, child) in [
        ("", "use super::AirOS;"),
        ("use login::f;", "mod tests { use super::*; }"),
        ("use login::f;", "use super::read::status;"),
        ("use login::f;", "use crate::error::Error;"),
        // (another crate's, and an inline module's)
        ("use std::io::login;", "use super::AirOS;"),
        (
            "mod login2 { pub fn f() {} } use login2::f;",
            "use super::AirOS;",
        ),
        (
            "mod tests { mod login { pub fn f() {} } use self::login::f; }",
            "use super::AirOS;",
        ),
    ] {
        assert_eq!(moved(parent, child).unwrap(), [""; 0], "{parent} / {child}");
    }
    for (child, said) in [
        (
            "use super::super::super::x;",
            "airos/login: super past the root",
        ),
        ("use super::*;", "airos/login: * of airos: not read"),
        ("use crate::*;", "airos/login: * of lib: not read"),
        ("use super as up;", "airos/login: super: not read"),
    ] {
        assert_eq!(moved("", child).unwrap_err(), said, "{child}");
    }
    let twice = copy.with(&[("airos.rs", airos)]).unwrap_err();
    assert_eq!(
        twice,
        "airos: airos.rs and airos/mod.rs, two files of one module"
    );
}

/// E03-REQ-01: a module that a `use` binds, anywhere in the file, by its name, its `as` or its
/// `self`, goes on to its own modules; and outside a `use`, a path's last word is an item, and `as`
/// ends the path, before another. In a copy, `active` writes paths into `airos/`, whose `login`
/// takes something of `active`'s.
#[test]
fn a_circle_through_a_bound_module_is_found() {
    let copy = Copy::of("crates/airos-tui-io").unwrap();
    let airos = copy.source("airos/mod.rs").unwrap();
    let active = copy.source("active.rs").unwrap();
    let written = |line: &str| {
        let active = format!("{active}\n{line}\n");
        copy.with(&[
            ("airos/mod.rs", airos),
            ("airos/login.rs", "use crate::active::Search;\n"),
            ("active.rs", active.as_str()),
        ])
    };
    let circle = ["a circle: active -> airos/login -> active".to_owned()];
    for line in [
        "use crate::airos; fn f() { airos::login::g() }",
        "use crate::airos as a; fn f() -> a::login::G { todo!() }",
        "fn f() { a::login::g() } use crate::{airos as a, clock::Stop};",
        "mod tests { use super::super::airos; } fn f() { airos::login::g() }",
        "use a as b; use crate::airos as a; fn f() { b::login::g() }",
        "use crate::airos; use airos::login as l; fn f() { l::g() }",
        // (a `use` may end at a module)
        "use crate::airos::login;",
        // (a `self` binds its module, which has modules of its own)
        "use crate::airos::{self, AirOS}; fn f() { airos::login::g() }",
        "use crate::airos::{self as a}; fn f() { a::login::g() }",
        // (outside a `use`, `as` is a cast or a qualified path's trait)
        "fn f() { crate::N as crate::airos::login::Size }",
        "fn f() { <crate::A as crate::airos::login::Reader>::read() }",
    ] {
        assert_eq!(written(line).unwrap(), circle, "{line}");
    }
    for line in [
        "",
        "use crate::airos as _; fn f() { airos::login::g() }",
        "use crate::airos::AirOS; fn f() { AirOS::login::g() }",
        "use std::io as airos; fn f() { airos::login::g() }",
        // (`login`, an item beside the module)
        "fn f() { crate::airos::login() }",
        "use crate::airos; fn f() { airos::login() }",
        "fn f() -> crate::airos::login { todo!() }",
        "fn f() { crate::airos::login!() }",
    ] {
        assert_eq!(written(line).unwrap(), [""; 0], "{line}");
    }
}

/// E03-REQ-01.1: a file of `src/` of more than 600 lines in a crate of the program, in a subfolder
/// too, and a binary's.
#[test]
fn a_long_file_is_found() {
    let copy = Copy::of("crates/airos-tui-io").unwrap();
    let long = |lines: usize| "//\n".repeat(lines);
    let with_read = |lines: usize| copy.with(&[("airos/read.rs", long(lines).as_str())]);
    assert_eq!(with_read(601).unwrap(), ["airos/read.rs: 601 lines"]);
    assert_eq!(with_read(600).unwrap(), [""; 0]);

    let copy = Copy::of("airos-tui").unwrap();
    let main = copy.source("main.rs").unwrap();
    let lines = main.lines().count();
    let main = long(601 - lines) + main;
    let found = copy.with(&[("main.rs", main.as_str())]);
    assert_eq!(found.unwrap(), ["main.rs: 601 lines"]);
}

/// E03-REQ-02.2: a binary is a crate of its own, which declares no module.
#[test]
fn a_binary_with_modules_is_refused() {
    let copy = Copy::of("airos-tui").unwrap();
    for path in ["main.rs", "bin/airos-tui-simulator.rs", "bin/other.rs"] {
        let source = copy.source(path).unwrap_or("fn main() {}\n");
        let source = format!("{source}mod x;\n");
        let refused = copy.with(&[(path, source.as_str())]);
        assert_eq!(
            refused.unwrap_err(),
            format!("{path}: a binary with modules")
        );
    }
    let inline = format!("{}mod tests {{}}\n", copy.source("main.rs").unwrap());
    assert_eq!(copy.with(&[("main.rs", inline.as_str())]).unwrap(), [""; 0]);
}

/// The roots of the crates of the program that are not among `roots`, those that were read.
fn not_read(roots: &[String]) -> Vec<&'static str> {
    let known = [
        "airos-tui/src/lib.rs",
        "airos-tui/src/main.rs",
        "airos-tui/src/bin/airos-tui-simulator.rs",
        "crates/airos-tui-io/src/lib.rs",
        "crates/airos-tui-flows/src/lib.rs",
    ];
    let missing = |known: &&str| !roots.iter().any(|root| root == known);
    known.into_iter().filter(missing).collect()
}

/// E03-REQ-03: the root of each crate of the program, its library's and each binary's, denies
/// clippy's `too_many_lines`, which CI's clippy enforces.
#[test]
fn the_ordered_crates_deny_long_functions() {
    let members = members().unwrap();
    let mut roots = Vec::new();
    for member in ORDERED
        .iter()
        .filter(|member| members.contains(&(**member).to_owned()))
    {
        for (path, source) in sources(&source_of(member)).unwrap() {
            if path == "lib.rs" || is_binary(&path) {
                let root = format!("{member}/src/{path}");
                assert!(denies_long_functions(&source).unwrap(), "{root}");
                roots.push(root);
            }
        }
    }
    assert_eq!(not_read(&roots), [""; 0]);
    // (E03-REQ-01.3: one that was not read is missed)
    let flows = "crates/airos-tui-flows/src/lib.rs";
    roots.retain(|root| root != flows);
    assert_eq!(not_read(&roots), [flows]);
    for (source, denies) in [
        ("#![deny(clippy::too_many_lines)]", true),
        (
            "#![forbid(unsafe_code)]\n#![deny(clippy::unwrap_used, clippy::too_many_lines)]",
            true,
        ),
        ("#![forbid(clippy::too_many_lines)]", true),
        ("// #![deny(clippy::too_many_lines)]", false),
        ("#![allow(clippy::too_many_lines)]", false),
        ("#![deny(clippy::too_many_arguments)]", false),
        ("#[deny(clippy::too_many_lines)]\nfn f() {}", false),
        (
            "#![deny(clippy::panic)]\nconst X: &str = \"clippy::too_many_lines)]\";",
            false,
        ),
        // (the file's leading inner attributes, not an inline module's)
        (
            "//! A crate.\n\n#![doc = \"]\"]\n#![cfg_attr(test, allow(dead_code))]\n\
             #![deny(clippy::too_many_lines)]\n\nmod x;\n",
            true,
        ),
        (
            "#![forbid(unsafe_code)]\n\nmod x;\nmod tests {\n    #![deny(clippy::too_many_lines)]\n}\n",
            false,
        ),
        (
            "#![forbid(unsafe_code)]\n#[cfg(test)]\nmod tests {\n#![deny(clippy::too_many_lines)]\n}",
            false,
        ),
    ] {
        assert_eq!(denies_long_functions(source).unwrap(), denies, "{source}");
    }
    let open = denies_long_functions("#![deny(clippy::too_many_lines)");
    assert_eq!(open.unwrap_err(), "an attribute with no end");
}

/// E03-REQ-06: no module of `ui/` uses the antenna's client, nor what would hide it from this test.
#[test]
fn the_interface_uses_no_client() {
    let copy = Copy::of("airos-tui").unwrap();
    let with =
        |path: &str, source: &str| copy.with(&[("ui/mod.rs", "pub mod theme;\n"), (path, source)]);
    for (source, used) in [
        ("use airos_tui_io::airos::AirOS;", "airos_tui_io::airos"),
        (
            "use airos_tui_io::{clock::Stop, http::Request};",
            "airos_tui_io::http",
        ),
        ("fn f(_: &DeviceLimits) {}", "DeviceLimits"),
        (
            "use airos_tui_device_limits::port::limits::DeviceLimits as Limits;",
            "DeviceLimits",
        ),
        (
            "fn f() -> ::airos_tui_io::http::Answer { todo!() }",
            "airos_tui_io::http",
        ),
        ("use {std::io, airos_tui_io::airos};", "airos_tui_io::airos"),
        ("use airos_tui_io::*;", "airos_tui_io::*"),
        ("use airos_tui_io::{self as io};", "airos_tui_io::self"),
        ("use airos_tui_io;", "airos_tui_io whole"),
        ("use airos_tui_io as io;", "airos_tui_io whole"),
    ] {
        let found = with("ui/theme.rs", source).unwrap();
        assert_eq!(found, [format!("ui/theme uses {used}")], "{source}");
    }
    let found = copy.with(&[("ui/mod.rs", "use airos_tui_io::airos;\n")]);
    assert_eq!(found.unwrap(), ["ui uses airos_tui_io::airos"]);
    for source in [
        "// use airos_tui_io::airos::AirOS;",
        "const X: &str = \"airos_tui_io::http::Request, DeviceLimits\";",
        "use airos_tui_io::clock::{self, Stop};",
        "use airos_tui_io::{clock::Clock, error::Error};",
        "fn f() -> airos_tui_io::found::Found { todo!() }",
    ] {
        assert_eq!(with("ui/theme.rs", source).unwrap(), [""; 0], "{source}");
    }
    // (modules outside `ui/`)
    for path in ["theme.rs", "uis/theme.rs"] {
        let found = with(path, "use airos_tui_io::airos::AirOS;").unwrap();
        assert_eq!(found, [""; 0], "{path}");
    }
}

/// The interface and what it is drawn with know nothing of the real sections, which stand on both: only
/// `lib.rs` puts them together. Each import planted in a copy is found.
#[test]
fn nothing_under_the_sections_knows_them() {
    let copy = Copy::of("airos-tui").unwrap();
    for known in [
        "sections",
        "sections/known",
        "sections/status",
        "app/state",
        "ui/sheet",
    ] {
        assert!(copy.modules.contains_key(known), "{known}");
    }
    for (path, module) in [
        ("app/run.rs", "app/run"),
        ("app/state/keys.rs", "app/state/keys"),
        ("ui/sheet.rs", "ui/sheet"),
    ] {
        for (line, section) in [
            ("use crate::sections::known::Known;", "sections/known"),
            ("fn f(_: &crate::sections::known::Way) {}", "sections/known"),
            ("use crate::sections::known as other;", "sections/known"),
        ] {
            let source = format!("{}\n{line}\n", copy.source(path).unwrap());
            let found = copy.with(&[(path, &source)]).unwrap();
            let expected = format!("{module} imports {section}, a section");
            assert!(found.contains(&expected), "{path}, {line}: {found:?}");
        }
    }
    let source = copy.source("discover.rs").unwrap();
    let source = format!("{source}\nuse crate::sections::known::Known;\n");
    assert_eq!(copy.with(&[("discover.rs", &source)]).unwrap(), [""; 0]);
}

/// E03-REQ-85: nothing in `airos-tui` has what asks an antenna, in any folder and in a binary too: only
/// the session's thread does, of `airos-tui-flows`. Each fault planted in a copy is found.
#[test]
fn only_the_sessions_thread_asks_the_antenna() {
    let copy = Copy::of("airos-tui").unwrap();
    for known in ["app/run.rs", "discover.rs", "main.rs", "ui/asked.rs"] {
        copy.source(known).unwrap();
    }
    assert_eq!(asking(&copy.sources).unwrap(), [""; 0]);
    for (line, what) in [
        ("use airos_tui_io::airos::AirOS;", "AirOS"),
        ("fn f(device: &AirOS) {}", "AirOS"),
        (
            "use airos_tui_io::{airos::{AirOS as Device, Scheme}};",
            "AirOS",
        ),
        ("fn f() -> airos_tui_io::airos::AirOS { g() }", "AirOS"),
        ("use airos_tui_io::http::Request;", "airos_tui_io::http"),
        (
            "use airos_tui_io::{clock::Stop, http};",
            "airos_tui_io::http",
        ),
        (
            "fn f() { ::airos_tui_io::http::ask() }",
            "airos_tui_io::http",
        ),
        ("use airos_tui_io::*;", "airos_tui_io::*"),
        ("use airos_tui_io as io;", "airos_tui_io whole"),
        (
            "use airos_tui_flows::session::Session;",
            "airos_tui_flows::session",
        ),
        (
            "use airos_tui_flows::{channel::Command, session::{self, Session}};",
            "airos_tui_flows::session",
        ),
        (
            "fn f(_: &airos_tui_flows::session::Session) {}",
            "airos_tui_flows::session",
        ),
        (
            "use airos_tui_flows::{self as flows};",
            "airos_tui_flows::self",
        ),
        ("use airos_tui_flows as flows;", "airos_tui_flows whole"),
    ] {
        for path in ["app/run.rs", "main.rs"] {
            let planted = Sources::from([(path.to_owned(), line.to_owned())]);
            let found = asking(&planted).unwrap();
            assert_eq!(found, [format!("{path} uses {what}")], "{line}");
        }
    }
    let run = copy.source("app/run.rs").unwrap();
    let planted = format!("{run}\nuse airos_tui_io::airos::AirOS;\n");
    let found = asking(&copy.changed(&[("app/run.rs", planted.as_str())]));
    assert_eq!(found.unwrap(), ["app/run.rs uses AirOS"]);
    for line in [
        "// use airos_tui_io::airos::AirOS;",
        "const X: &str = \"AirOS, airos_tui_io::http, airos_tui_flows::session\";",
        "fn f(e: &Error) -> bool { matches!(e, Error::AirOS(_)) }",
        "use airos_tui_io::airos::Scheme;",
        "use airos_tui_flows::{channel::Command, runner::Running};",
        "fn session() { http::f() }",
    ] {
        let found = asking(&Sources::from([("app/run.rs".to_owned(), line.to_owned())]));
        assert_eq!(found.unwrap(), [""; 0], "{line}");
    }
}

/// E03-REQ-68, E03-REQ-70, E03-REQ-71, E03-REQ-73, E03-REQ-74.1: what draws the screen stays in its
/// place; each fault planted in a file is found, named, and none where it may be; and in a copy of
/// a crate, each by its file.
#[test]
fn what_draws_the_screen_stays_in_its_place() {
    let program = "airos-tui";
    let found = |path: &str, source: &str| out_of_place(program, path, source).unwrap();
    for (path, source, what) in [
        (
            "ui/planted.rs",
            "fn f() { let _ = ratatui::init(); }",
            "ratatui::init",
        ),
        (
            "planted.rs",
            "use ratatui::{Terminal, restore};",
            "ratatui::restore",
        ),
        (
            "planted.rs",
            "fn f() { ::ratatui::run(|_| Ok(())) }",
            "ratatui::run",
        ),
        (
            "planted.rs",
            "fn f() { ratatui::try_init_with_options(o); }",
            "ratatui::try_init_with_options",
        ),
        ("planted.rs", "use ratatui::*;", "ratatui::*"),
        ("planted.rs", "use ratatui::{self as tui};", "ratatui::self"),
        ("planted.rs", "use ratatui as tui;", "ratatui as tui"),
        (
            "planted.rs",
            "fn f(_: ratatui::DefaultTerminal) {}",
            "DefaultTerminal",
        ),
        (
            "planted.rs",
            "fn f() { std::panic::set_hook(Box::new(|_| {})); }",
            "set_hook",
        ),
        (
            "ui/frame.rs",
            "fn f() { let _ = std::panic::take_hook(); }",
            "take_hook",
        ),
        ("ui/planted.rs", "fn f() { println!(\"x\"); }", "println!"),
        (
            "ui/planted.rs",
            "fn f() { std::eprint!(\"x\"); }",
            "eprint!",
        ),
        ("ui/planted.rs", "fn f() { dbg!(1); }", "dbg!"),
        ("ui/planted.rs", "use ratatui::style::Color;", "Color"),
        ("planted.rs", "fn f(c: ratatui::style::Color) {}", "Color"),
        (
            "ui/planted.rs",
            "fn f(s: Style) -> Style { s.on_light_blue() }",
            ".on_light_blue()",
        ),
        (
            "ui/list.rs",
            "fn f(s: &str) -> Span<'_> { s.red() }",
            ".red()",
        ),
        ("ui/planted.rs", "use ratatui::symbols::border;", "symbols"),
        (
            "ui/planted.rs",
            "fn f(b: Block) -> Block { b.border_set(SET) }",
            "border_set",
        ),
        (
            "ui/planted.rs",
            "fn f(b: Block) -> Block { b.border_type(BorderType::Thick) }",
            "BorderType",
        ),
        (
            "ui/planted.rs",
            "fn f(l: List) -> List { l.highlight_symbol(\">\") }",
            "highlight_symbol",
        ),
        (
            "ui/planted.rs",
            "fn f(t: Tabs) -> Tabs { t.divider(\"|\") }",
            "divider",
        ),
    ] {
        assert_eq!(
            found(path, source),
            BTreeSet::from([what.to_owned()]),
            "{source}"
        );
    }
    for (path, source) in [
        (
            "ui/theme.rs",
            "use ratatui::style::Color; fn f(s: Style) -> Style { s.on_blue() }",
        ),
        (
            "ui/glyphs.rs",
            "use ratatui::symbols::border; const B: border::Set = border::PLAIN;",
        ),
        (
            "ui/planted.rs",
            "// println!(\"x\"), Color, symbols, ratatui::init()",
        ),
        (
            "ui/planted.rs",
            "const X: &str = \"ratatui::init() set_hook Color .red() divider\";",
        ),
        (
            "ui/planted.rs",
            "fn f(t: &mut ratatui::Terminal<B>) { let _ = t.draw(|_| {}); }",
        ),
        (
            "ui/planted.rs",
            "fn f(s: Colors, t: Token) -> Look { s.other(); t.red }",
        ),
        ("planted.rs", "fn f() { println!(\"x\"); }"),
    ] {
        assert_eq!(found(path, source), BTreeSet::new(), "{source}");
    }
    let hook = "fn f() { std::panic::set_hook(Box::new(|_| {})); }";
    assert_eq!(
        found("panic.rs", hook),
        BTreeSet::from(["set_hook".to_owned()])
    );
    assert_eq!(out_of_place(HOOK.0, HOOK.1, hook).unwrap(), BTreeSet::new());

    let copy = Copy::of(program).unwrap();
    assert_eq!(copy.misplaced(&[]).unwrap(), [""; 0]);
    let theme = copy.source(THEME).unwrap();
    let planted = copy.misplaced(&[("ui/frame.rs", theme), ("ui/text.rs", hook)]);
    let names = ["ui/frame.rs has Color", "ui/text.rs has set_hook"];
    assert_eq!(planted.unwrap(), names);
    let io = Copy::of(HOOK.0).unwrap();
    assert!(
        tokens(io.source(HOOK.1).unwrap())
            .unwrap()
            .contains(&"set_hook")
    );
    assert_eq!(io.misplaced(&[]).unwrap(), [""; 0]);
    let planted = io.misplaced(&[("data.rs", hook)]).unwrap();
    assert_eq!(planted, ["data.rs has set_hook"]);
}

/// The same, in the sources of every crate of the program.
#[test]
fn nothing_that_draws_the_screen_is_out_of_its_place() {
    let members = members().unwrap();
    assert!(members.iter().any(|member| member == HOOK.0));
    for member in members
        .iter()
        .filter(|member| ORDERED.contains(&member.as_str()))
    {
        let sources = sources(&source_of(member)).unwrap();
        assert_eq!(misplaced(member, &sources).unwrap(), [""; 0], "{member}");
    }
}

/// E03-REQ-14.1: of every file of the workspace's `src/`, only the command line's search and what
/// Ctrl+C does there name `stop_at_ctrl_c`: each search of the interface has a stop of its own.
#[test]
fn only_the_command_line_stops_at_ctrl_c() {
    let mut naming = Vec::new();
    for member in members().unwrap() {
        for (path, source) in sources(&source_of(&member)).unwrap() {
            if tokens(&source).unwrap().contains(&"stop_at_ctrl_c") {
                naming.push(format!("{member}/src/{path}"));
            }
        }
    }
    assert_eq!(
        naming,
        ["airos-tui/src/discover.rs", "airos-tui/src/interrupt.rs"]
    );
}

/// E02-REQ-81.1.
#[test]
fn the_helpers_of_the_tests_are_only_dev_dependencies() {
    let root = rust_dir();
    let mut takers = Vec::new();
    for manifest in files(&root, |file| file.ends_with("Cargo.toml")).unwrap() {
        let text = fs::read_to_string(root.join(&manifest)).unwrap();
        let (dev, others) = named(&text);
        assert_eq!(others, [""; 0], "{}", manifest.display());
        takers.extend((!dev.is_empty()).then_some(manifest));
    }
    for taker in ["airos-tui", "crates/airos-tui-io", "units/core-config"] {
        let manifest = Path::new(taker).join("Cargo.toml");
        assert!(takers.contains(&manifest), "{taker}: {takers:?}");
    }

    let line = format!("{TESTING} = {{ path = \"x\" }}");
    for (table, is_dev) in [
        ("[dev-dependencies]", true),
        ("[target.'cfg(unix)'.dev-dependencies]", true),
        ("[dependencies]", false),
        ("[build-dependencies]", false),
        ("[workspace.dependencies]", false),
        (
            "[dev-dependencies]\n[target.'cfg(unix)'.dependencies]",
            false,
        ),
    ] {
        let text = format!("[package]\nname = \"x\"\n{table}\n# {TESTING}\n{line}\n");
        let expected = (vec![line.as_str()], Vec::new());
        let (dev, others) = expected;
        let expected = if is_dev { (dev, others) } else { (others, dev) };
        assert_eq!(named(&text), expected, "{table}");
    }
    for (table, is_dev) in [("dev-dependencies", true), ("dependencies", false)] {
        let text = format!("[{table}.{TESTING}]\npath = \"x\"\n");
        let (dev, others) = named(&text);
        assert_eq!((dev.len(), others.len()), (is_dev.into(), (!is_dev).into()));
    }
    let renamed = format!("[dependencies]\nx = {{ package = \"{TESTING}\" }}\n");
    assert_eq!(named(&renamed).1.len(), 1);
}
