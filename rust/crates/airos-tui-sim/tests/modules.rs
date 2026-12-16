//! How the crate's modules stand to each other (E01-REQ-64, 64.1, 70), read from their sources:
//! they import each other with no circle, nothing but the command line imports the command line's,
//! and no comment names Python's code by a line number, which moves.
//!
//! The second test plants each fault in a copy of the sources, in memory, to see that it is found.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

type R<T> = Result<T, String>;

/// The modules of the command line: no other may import them, so neither the device nor the webs
/// do.
const COMMAND_LINE: [&str; 2] = ["argparse", "cli"];

fn folder(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

/// The files of a folder and of those in it, each with its text.
fn files(folder: &Path) -> R<BTreeMap<PathBuf, String>> {
    let mut out = BTreeMap::new();
    let error = |e: std::io::Error| format!("{}: {e}", folder.display());
    for entry in std::fs::read_dir(folder).map_err(error)? {
        let path = entry.map_err(error)?.path();
        if path.is_dir() {
            out.extend(files(&path)?);
        } else if path.extension().is_some_and(|e| e == "rs" || e == "py") {
            let text = std::fs::read_to_string(&path).map_err(error)?;
            out.insert(path, text);
        }
    }
    Ok(out)
}

/// The crate's modules, each with its source. All of them are files of `src/`, one per module.
fn modules() -> R<BTreeMap<String, String>> {
    let src = folder("src");
    let mut out = BTreeMap::new();
    for (path, text) in files(&src)? {
        let name = path.file_stem().and_then(|name| name.to_str());
        let name = name.ok_or_else(|| format!("{}: no name", path.display()))?;
        if path.parent() != Some(&src) {
            return Err(format!("{}: not a file of src/", path.display()));
        }
        if name != "lib" {
            out.insert(name.to_owned(), text);
        }
    }
    Ok(out)
}

/// A regex, compiled once, or why it does not compile.
type Pattern = LazyLock<R<Regex>>;

fn compiled(pattern: &str) -> R<Regex> {
    Regex::new(pattern).map_err(|e| e.to_string())
}

/// A comment, a literal or a lifetime; or, as a group, a word, `::` or another mark.
static TOKEN: Pattern = LazyLock::new(|| {
    let literal = r##"b?r"[^"]*"|b?r#".*?"#|b?"(?:[^"\\]|\\.)*"|b?'(?:[^'\\]|\\[^']+|\\')'|'\w+"##;
    compiled(&format!(r"(?s)//[^\n]*|/\*.*?\*/|{literal}|(\w+|::|\S)"))
});

/// The first name of each path that a module takes from the crate's root: `crate::a`, `crate::{a,
/// b::c}` and, with a `super` for each module it is in, `super::a`.
fn imports(source: &str) -> R<BTreeSet<String>> {
    let token = TOKEN.as_ref().map_err(Clone::clone)?;
    let tokens: Vec<&str> = token
        .captures_iter(source)
        .filter_map(|found| Some(found.get(1)?.as_str()))
        .collect();
    let at = |i: usize| tokens.get(i).copied().unwrap_or_default();
    let mut out = BTreeSet::new();
    // the braces that are open, and how many were when each module inside this one began
    let (mut open, mut inside) = (0, Vec::new());
    let mut i = 0;
    while i < tokens.len() {
        let mut root = false;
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
            "crate" if at(i + 1) == "::" => root = true,
            "crate" if at(i + 1) != ")" => return Err(format!("crate {}: not read", at(i + 1))),
            "super" => {
                let mut up = 0;
                while at(i) == "super" && at(i + 1) == "::" {
                    (up, i) = (up + 1, i + 2);
                }
                i -= usize::from(up > 0) * 2; // (to the last one)
                root = up > inside.len();
            }
            _ => {}
        }
        if root {
            let names = first_names(&tokens[i + 2..]);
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

fn graph() -> R<Graph> {
    let mut out = Graph::new();
    for (name, source) in modules()? {
        let mut imports = imports(&source).map_err(|e| format!("{name}: {e}"))?;
        imports.remove(&name);
        out.insert(name, imports);
    }
    Ok(out)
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

/// What is wrong with how the modules import each other.
fn problems(graph: &Graph) -> R<Vec<String>> {
    let mut out = Vec::new();
    let own = |name: &String| COMMAND_LINE.contains(&name.as_str());
    for (name, imports) in graph {
        for import in imports {
            if !graph.contains_key(import) {
                return Err(format!("{name} imports {import}, which is no module"));
            }
            if own(import) && !own(name) {
                out.push(format!("{name} imports {import}, of the command line"));
            }
        }
    }
    if let Some(circle) = circle(graph) {
        out.push(format!(
            "a circle: {} -> {}",
            circle.join(" -> "),
            circle[0]
        ));
    }
    Ok(out)
}

/// The places of a text that name Python's code by its line: a file or a mark, `:` and a number.
fn python_lines(text: &str) -> R<Vec<&str>> {
    static LINE: Pattern = LazyLock::new(|| compiled(r"(?m)^.*(?:\.py|`):\d.*$"));
    let line = LINE.as_ref().map_err(Clone::clone)?;
    Ok(line.find_iter(text).map(|m| m.as_str().trim()).collect())
}

#[test]
fn the_modules_import_only_downwards_and_no_comment_names_a_line() {
    let graph = graph().unwrap();
    assert!(graph.len() > 20, "{:?}", graph.keys());
    assert_eq!(problems(&graph).unwrap(), [""; 0]);
    let sources = ["src", "tests"].map(|name| files(&folder(name)).unwrap());
    for (path, text) in sources.iter().flatten() {
        let found = python_lines(text).unwrap();
        assert!(found.is_empty(), "{}: {found:?}", path.display());
    }
}

#[test]
fn each_fault_planted_in_a_copy_is_found() {
    let (modules, graph) = (modules().unwrap(), graph().unwrap());
    let planted = |module: &str, line: &str| {
        let mut copy = graph.clone();
        copy.insert(
            module.into(),
            imports(&format!("{}{line}", modules[module]))?,
        );
        problems(&copy)
    };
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
    ] {
        assert_eq!(planted("device", line).unwrap(), [""; 0], "{line}");
    }
    assert_eq!(
        planted("web8", "use crate::argparse::Type;").unwrap(),
        ["web8 imports argparse, of the command line"]
    );
    for line in ["use crate::nothing;", "use crate::*;", "use crate as root;"] {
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
