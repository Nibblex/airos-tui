//! How the crates of the workspace are put together, read from their sources. In each, the modules
//! import each other with no circle, its root included (E02-REQ-79; E01-REQ-64); nothing but the
//! simulator's command line imports the command line's modules (E01-REQ-64.1); and no comment names
//! Python's code by a line number, which moves (E01-REQ-70). And no program links the crate of the
//! tests' helpers (E02-REQ-81.1).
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

/// A crate's modules and its root, each with its source.
type Modules = BTreeMap<String, String>;

/// Those of the library in `src`. All of them are files of that folder, one per module. A binary
/// there is a crate of its own, with no module.
fn modules(src: &Path) -> Result<Modules> {
    let mut out = Modules::new();
    for file in files(src, |file| file.extension().is_some_and(|e| e == "rs"))? {
        let text = at(&file, fs::read_to_string(src.join(&file)))?;
        let name = file.file_stem().unwrap_or_default().to_string_lossy();
        let folder = file.parent().unwrap_or(Path::new(""));
        if name == "main" || folder == Path::new("bin") {
            let tokens = tokens(&text)?;
            if tokens.windows(3).any(|t| t[0] == "mod" && t[2] == ";") {
                return Err(format!("{}: a binary with modules", file.display()));
            }
        } else if folder == Path::new("") {
            out.insert(name.into_owned(), text);
        } else {
            return Err(format!("{}: not a file of src/", file.display()));
        }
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

/// The first name of each path that a source takes from the crate's root: `crate::a`, `crate::{a,
/// b::c}` and, with a `super` for each module it is in, `super::a`. In the root itself, `is_root`,
/// also `self::a`, what it has a `use` of, and the start of any other path, `a::b`.
fn imports(source: &str, is_root: bool) -> Result<BTreeSet<String>> {
    let tokens = tokens(source)?;
    let at = |i: usize| tokens.get(i).copied().unwrap_or_default();
    let mut out = BTreeSet::new();
    // the braces that are open, and how many were when each module inside this one began
    let (mut open, mut inside) = (0, Vec::new());
    let mut i = 0;
    while i < tokens.len() {
        // where what it takes from the root starts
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
            "crate" if at(i + 1) == "::" => from = Some(i + 2),
            "crate" if at(i + 1) != ")" => return Err(format!("crate {}: not read", at(i + 1))),
            "super" => {
                let mut up = 0;
                while at(i) == "super" && at(i + 1) == "::" {
                    (up, i) = (up + 1, i + 2);
                }
                if at(i) == "super" && at(i + 1) != ")" {
                    return Err(format!("super {}: not read", at(i + 1)));
                }
                let past = up > inside.len() || (is_root && up == inside.len());
                from = past.then_some(i);
                i -= usize::from(up > 0) * 2; // (to the last one)
            }
            "self" if is_root && inside.is_empty() && at(i + 1) == "::" => from = Some(i + 2),
            "use" if is_root => from = Some(i + 1),
            _ if is_root && at(i + 1) == "::" && (i == 0 || at(i - 1) != "::") => from = Some(i),
            _ => {}
        }
        if let Some(from) = from {
            let names = first_names(tokens.get(from..).unwrap_or_default());
            out.extend(names.into_iter().map(str::to_owned));
        }
        i += 1;
    }
    Ok(out)
}

/// The first name of a path, or of each path of the group that it is.
fn first_names<'a>(tokens: &[&'a str]) -> Vec<&'a str> {
    if tokens.first() != Some(&"{") {
        return tokens.iter().take(1).copied().collect();
    }
    let (mut depth, mut out) = (0, Vec::new());
    for pair in tokens.windows(2) {
        match pair[0] {
            "{" => depth += 1,
            "}" => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            break;
        }
        if depth == 1 && matches!(pair[0], "{" | ",") && pair[1] != "}" {
            out.push(pair[1]);
        }
    }
    out
}

/// What each module imports, but itself.
type Graph = BTreeMap<String, BTreeSet<String>>;

/// The modules that `source`, the one called `name`, imports. What a module takes from the crate
/// and is none of its modules is the root's, but for a `*` or a `self`, which would hide the modules
/// that it names afterwards; what the root names and is none is another crate's, or its own.
fn imported_by(name: &str, source: &str, modules: &Modules) -> Result<BTreeSet<String>> {
    let is_root = name == ROOT;
    let names = imports(source, is_root).map_err(|e| format!("{name}: {e}"))?;
    let mut out = BTreeSet::new();
    for import in names {
        if modules.contains_key(&import) {
            out.insert(import);
        } else if !is_root {
            if matches!(import.as_str(), "*" | "self") {
                return Err(format!("{name}: the root's {import}: not read"));
            }
            out.insert(ROOT.to_owned());
        }
    }
    out.remove(name);
    Ok(out)
}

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

fn source_of(member: &str) -> std::path::PathBuf {
    rust_dir().join(member).join("src")
}

#[test]
fn no_crate_has_a_circle_and_no_comment_names_a_line() {
    let members = members().unwrap();
    for known in ["airos-tui", "crates/airos-tui-io", "crates/airos-tui-sim"] {
        assert!(members.iter().any(|m| m == known), "{known}: {members:?}");
    }
    for member in &members {
        let graph = graph(&modules(&source_of(member)).unwrap()).unwrap();
        assert!(graph.contains_key(ROOT), "{member}: {:?}", graph.keys());
        let is_simulator = member == "crates/airos-tui-sim";
        assert!(graph.len() > 20 || !is_simulator, "{:?}", graph.keys());
        let command_line = if is_simulator { &COMMAND_LINE[..] } else { &[] };
        assert_eq!(problems(&graph, command_line), [""; 0], "{member}");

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
    modules: Modules,
    graph: Graph,
}

impl Copy {
    fn of(member: &str) -> Result<Self> {
        let modules = modules(&source_of(member))?;
        let graph = graph(&modules)?;
        Ok(Self { modules, graph })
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
        "use crate::{self as root};",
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
