//! The part of Python 3.15.3's `argparse` that the simulator's command line uses (C1): its
//! optionals (`store`, `store_true`, `help`), their `type` (`str`, `int`, `float`) and `choices`,
//! unique-prefix abbreviations (`allow_abbrev`), `--x=v`, the usage line, the help, and the
//! errors, each in argparse's order, wording and layout (`HelpFormatter`, `textwrap`, `difflib`'s
//! suggestions). Positionals, `nargs` other than 0 and 1, groups and colors are not reproduced:
//! the parser has none of them.
//!
//! argparse's messages go through `core-i18n`'s `tr` when they are used, as `cli.py` routes
//! argparse's `_` through the simulator's catalog: `usage: `, `options` and the errors that have a
//! Spanish entry come out translated. The ones Python's catalog lacks (`%(prog)s: error: …`,
//! `ambiguous option: …`, `ignored explicit argument %r`, the suggestion) have an entry in the
//! Rust copy whose value is the English msgid itself, so they stay English, as in Python.

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_core_i18n::port::repr::repr;
use airos_tui_sim_data::port::py;

/// What an option takes: nothing (`store_true`, `help`) or one value of a type.
#[derive(Clone, Debug)]
pub enum Kind {
    /// `-h/--help`: prints the help and exits 0.
    Help,
    /// `action="store_true"`.
    Flag,
    /// One value, converted by the type and checked against the choices.
    Value(Type, Choices),
}

/// An option's `type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Str,
    Int,
    Float,
}

impl Type {
    fn name(self) -> &'static str {
        match self {
            Type::Str => "str",
            Type::Int => "int",
            Type::Float => "float",
        }
    }
}

/// An option's `choices`, in their order.
#[derive(Clone, Debug)]
pub enum Choices {
    None,
    Ints(Vec<i64>),
    Strs(Vec<&'static str>),
}

impl Choices {
    /// `str()` of each choice.
    fn texts(&self) -> Option<Vec<String>> {
        match self {
            Choices::None => None,
            Choices::Ints(values) => Some(values.iter().map(i64::to_string).collect()),
            Choices::Strs(values) => Some(values.iter().map(|s| (*s).to_owned()).collect()),
        }
    }
}

/// An optional argument, as `add_argument` defined it; `metavar` and `help` translated when the
/// parser was built, as Python calls `tr` then.
#[derive(Clone, Debug)]
pub struct Action {
    pub dest: &'static str,
    pub options: Vec<&'static str>,
    pub kind: Kind,
    pub metavar: Option<String>,
    pub help: Option<String>,
}

/// An int as Python holds it: its `str()`, and its value when it fits an `i64`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PyInt {
    pub text: String,
    pub value: Option<i64>,
}

/// A parsed value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Str(String),
    Int(PyInt),
    Float(f64),
}

/// How parsing ended without a namespace: argparse's exit, with what it wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exit {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The parser: `ArgumentParser(description=...)` and its options, in `add_argument`'s order.
pub struct Parser {
    pub prog: String,
    pub description: String,
    pub actions: Vec<Action>,
    /// `_('options')`, translated when the parser was built.
    options_title: String,
    /// `COLUMNS`, as `shutil.get_terminal_size` reads it (`None` when unset or not an int).
    columns: Option<String>,
}

/// The values of the options given, by `dest`; the defaults are the caller's.
pub type Namespace = Vec<(&'static str, Value)>;

/// An `ArgumentError`: the action's name (`-v/--verbose`), if any, and its message.
struct ArgumentError {
    argument: Option<String>,
    message: String,
}

impl ArgumentError {
    fn of(action: &Action, message: String) -> Self {
        ArgumentError {
            argument: Some(action.options.join("/")),
            message,
        }
    }

    /// `str(err)`, in the language in use.
    fn text(&self) -> String {
        match &self.argument {
            None => self.message.clone(),
            Some(name) => percent(
                &tr("argument %(argument_name)s: %(message)s", &[]),
                &[
                    ("argument_name", Fmt::S(name)),
                    ("message", Fmt::S(&self.message)),
                ],
            ),
        }
    }
}

/// What parsing stopped on: an argparse error, or the help.
enum Stop {
    Error(ArgumentError),
    Help,
}

/// `(action, option_string, sep, explicit_arg)` of `_parse_optional`; the action as its index.
type OptionTuple = (Option<usize>, String, Option<String>, Option<String>);

impl Parser {
    /// `ArgumentParser(description=description)` with its `-h/--help`, the language in use
    /// translating argparse's own texts.
    pub fn new(prog: &str, description: String, columns: Option<String>) -> Self {
        let help = Action {
            dest: "help",
            options: vec!["-h", "--help"],
            kind: Kind::Help,
            metavar: None,
            help: Some(tr("show this help message and exit", &[])),
        };
        Parser {
            prog: prog.to_owned(),
            description,
            actions: vec![help],
            options_title: tr("options", &[]),
            columns,
        }
    }

    pub fn add(&mut self, action: Action) {
        self.actions.push(action);
    }

    /// `parse_args(args)`: the options given, in their order, or the exit argparse makes.
    pub fn parse_args(&self, args: &[String]) -> Result<Namespace, Exit> {
        match self.parse_known(args) {
            Ok((namespace, extras)) if extras.is_empty() => Ok(namespace),
            Ok((_, extras)) => {
                let message = percent1(&tr("unrecognized arguments: %s", &[]), &extras.join(" "));
                Err(self.error(&message))
            }
            Err(Stop::Error(err)) => Err(self.error(&err.text())),
            Err(Stop::Help) => Err(Exit {
                code: 0,
                stdout: self.format_help(),
                stderr: String::new(),
            }),
        }
    }

    /// `error(message)`: the usage and `prog: error: message` on standard error, exit 2.
    pub fn error(&self, message: &str) -> Exit {
        let line = percent(
            &tr("%(prog)s: error: %(message)s\n", &[]),
            &[("prog", Fmt::S(&self.prog)), ("message", Fmt::S(message))],
        );
        Exit {
            code: 2,
            stdout: String::new(),
            stderr: self.format_usage() + &line,
        }
    }

    // -- parsing ---------------------------------------------------------------------------

    fn option_action(&self, option: &str) -> Option<usize> {
        self.actions
            .iter()
            .position(|action| action.options.contains(&option))
    }

    /// Every option string, in `_option_string_actions`' order, with its action.
    fn option_strings(&self) -> impl Iterator<Item = (&'static str, usize)> + '_ {
        self.actions
            .iter()
            .enumerate()
            .flat_map(|(i, action)| action.options.iter().map(move |option| (*option, i)))
    }

    /// `_parse_optional`: `None` for a positional ('A'), else what the option may be ('O').
    fn parse_optional(&self, arg: &str) -> Option<Vec<OptionTuple>> {
        let mut chars = arg.chars();
        if chars.next() != Some('-') {
            return None;
        }
        if let Some(i) = self.option_action(arg) {
            return Some(vec![(Some(i), arg.to_owned(), None, None)]);
        }
        if arg.chars().count() == 1 {
            return None;
        }
        if let Some((option, explicit)) = arg.split_once('=')
            && let Some(i) = self.option_action(option)
        {
            return Some(vec![(
                Some(i),
                option.to_owned(),
                Some("=".to_owned()),
                Some(explicit.to_owned()),
            )]);
        }
        let tuples = self.option_tuples(arg);
        if !tuples.is_empty() {
            return Some(tuples);
        }
        // `_negative_number_matcher` (`-\.?\d`); the parser has no option that looks like one
        let mut rest = arg.chars().skip(1).peekable();
        if rest.peek() == Some(&'.') {
            rest.next();
        }
        if rest.next().is_some_and(|c| py::py_decimal(c).is_some()) {
            return None;
        }
        if arg.contains(' ') {
            return None;
        }
        Some(vec![(None, arg.to_owned(), None, None)])
    }

    /// `_get_option_tuples`: the options an abbreviation or a short option with its value
    /// attached may be.
    fn option_tuples(&self, arg: &str) -> Vec<OptionTuple> {
        let (prefix, sep, explicit) = match arg.split_once('=') {
            Some((prefix, explicit)) => (prefix, Some("=".to_owned()), Some(explicit.to_owned())),
            None => (arg, None, None),
        };
        let mut result = Vec::new();
        let second = arg.chars().nth(1);
        if second == Some('-') {
            for (option, i) in self.option_strings() {
                if option.starts_with(prefix) {
                    result.push((Some(i), option.to_owned(), sep.clone(), explicit.clone()));
                }
            }
        } else {
            let split = arg.char_indices().nth(2).map_or(arg.len(), |(at, _)| at);
            let (short, short_explicit) = arg.split_at(split);
            for (option, i) in self.option_strings() {
                if option == short {
                    result.push((
                        Some(i),
                        option.to_owned(),
                        Some(String::new()),
                        Some(short_explicit.to_owned()),
                    ));
                } else if option.starts_with(prefix) {
                    result.push((Some(i), option.to_owned(), sep.clone(), explicit.clone()));
                }
            }
        }
        result
    }

    /// `_parse_known_args`: the namespace and the extras, or where it stopped.
    fn parse_known(&self, args: &[String]) -> Result<(Namespace, Vec<String>), Stop> {
        let mut options: Vec<Option<Vec<OptionTuple>>> = vec![None; args.len()];
        let mut pattern = Vec::with_capacity(args.len());
        let mut iter = args.iter().enumerate();
        while let Some((i, arg)) = iter.next() {
            if arg == "--" {
                pattern.push('-');
                pattern.extend(iter.by_ref().map(|_| 'A'));
                break;
            }
            match self.parse_optional(arg) {
                None => pattern.push('A'),
                Some(tuples) => {
                    options[i] = Some(tuples);
                    pattern.push('O');
                }
            }
        }
        let mut namespace = Namespace::new();
        let mut extras = Vec::new();
        let last_option = options.iter().rposition(Option::is_some);
        let mut start = 0;
        while let Some(last) = last_option.filter(|&last| start <= last) {
            let next = (start..=last)
                .find(|&i| options[i].is_some())
                .unwrap_or(last);
            if options[start].is_none() {
                extras.extend(args[start..next].iter().cloned());
                start = next;
            }
            let tuples = options[start].clone().unwrap_or_default();
            start =
                self.consume_optional(args, &pattern, start, tuples, &mut namespace, &mut extras)?;
        }
        extras.extend(args[start.min(args.len())..].iter().cloned());
        Ok((namespace, extras))
    }

    fn consume_optional(
        &self,
        args: &[String],
        pattern: &[char],
        start: usize,
        tuples: Vec<OptionTuple>,
        namespace: &mut Namespace,
        extras: &mut Vec<String>,
    ) -> Result<usize, Stop> {
        if tuples.len() > 1 {
            let matches: Vec<&str> = tuples
                .iter()
                .map(|(_, option, _, _)| option.as_str())
                .collect();
            let message = percent(
                &tr("ambiguous option: %(option)s could match %(matches)s", &[]),
                &[
                    ("option", Fmt::S(&args[start])),
                    ("matches", Fmt::S(&matches.join(", "))),
                ],
            );
            return Err(Stop::Error(ArgumentError {
                argument: None,
                message,
            }));
        }
        let Some((mut action, mut option, mut sep, mut explicit)) = tuples.into_iter().next()
        else {
            return Ok(start + 1);
        };
        let mut taken: Vec<(usize, Vec<String>)> = Vec::new();
        let stop;
        loop {
            let Some(i) = action else {
                extras.push(args[start].clone());
                return Ok(start + 1);
            };
            let takes_one = matches!(self.actions[i].kind, Kind::Value(..));
            if let Some(arg) = explicit.clone() {
                if !takes_one && option.chars().nth(1) != Some('-') && !arg.is_empty() {
                    if sep.as_deref().is_some_and(|s| !s.is_empty()) || arg.starts_with('-') {
                        return Err(ignored(&self.actions[i], &arg));
                    }
                    taken.push((i, Vec::new()));
                    let first = arg.chars().next().unwrap_or('-');
                    let rest = &arg[first.len_utf8()..];
                    let flag = option.chars().next().unwrap_or('-');
                    option = format!("{flag}{first}");
                    if let Some(next) = self.option_action(&option) {
                        action = Some(next);
                        if rest.is_empty() {
                            sep = None;
                            explicit = None;
                        } else if let Some(value) = rest.strip_prefix('=') {
                            sep = Some("=".to_owned());
                            explicit = Some(value.to_owned());
                        } else {
                            sep = Some(String::new());
                            explicit = Some(rest.to_owned());
                        }
                    } else {
                        extras.push(format!("{flag}{arg}"));
                        stop = start + 1;
                        break;
                    }
                } else if takes_one {
                    stop = start + 1;
                    taken.push((i, vec![arg]));
                    break;
                } else {
                    return Err(ignored(&self.actions[i], &arg));
                }
            } else {
                let count = if takes_one {
                    if pattern.get(start + 1) != Some(&'A') {
                        let message = tr("expected one argument", &[]);
                        return Err(Stop::Error(ArgumentError::of(&self.actions[i], message)));
                    }
                    1
                } else {
                    0
                };
                stop = start + 1 + count;
                taken.push((i, args[start + 1..stop].to_vec()));
                break;
            }
        }
        for (i, values) in taken {
            self.take_action(i, values, namespace)?;
        }
        Ok(stop)
    }

    /// `take_action`: convert and check the value, then store it (or print the help).
    fn take_action(
        &self,
        i: usize,
        values: Vec<String>,
        namespace: &mut Namespace,
    ) -> Result<(), Stop> {
        let action = &self.actions[i];
        let value = match (&action.kind, values.as_slice()) {
            (Kind::Help, _) => return Err(Stop::Help),
            (Kind::Flag, _) => Value::Bool(true),
            (Kind::Value(ty, choices), [text]) => {
                let value = convert(*ty, text).ok_or_else(|| {
                    let message = percent(
                        &tr("invalid %(type)s value: %(value)r", &[]),
                        &[("type", Fmt::S(ty.name())), ("value", Fmt::R(text))],
                    );
                    Stop::Error(ArgumentError::of(action, message))
                })?;
                check_choice(action, choices, &value).map_err(Stop::Error)?;
                value
            }
            (Kind::Value(..), _) => return Ok(()),
        };
        namespace.retain(|(dest, _)| *dest != action.dest);
        namespace.push((action.dest, value));
        Ok(())
    }

    // -- formatting ------------------------------------------------------------------------

    /// The formatter's width: `COLUMNS` (when a positive int) or 80, less 2.
    fn width(&self) -> i64 {
        let columns = self
            .columns
            .as_deref()
            .and_then(|text| py::py_int(text).ok())
            .filter(|&columns| columns > 0)
            .unwrap_or(80);
        columns.saturating_sub(2)
    }

    /// The text of an option in the usage and the help: its metavar, or its choices.
    fn args_string(action: &Action) -> String {
        match (&action.metavar, &action.kind) {
            (Some(metavar), _) => metavar.clone(),
            (None, Kind::Value(_, choices)) => match choices.texts() {
                Some(texts) => format!("{{{}}}", texts.join(",")),
                None => action.dest.to_uppercase(),
            },
            (None, _) => action.dest.to_uppercase(),
        }
    }

    fn invocation(action: &Action) -> String {
        match action.kind {
            Kind::Help | Kind::Flag => action.options.join(", "),
            Kind::Value(..) => format!(
                "{} {}",
                action.options.join(", "),
                Self::args_string(action)
            ),
        }
    }

    /// `print_usage`'s text: `usage: …` and a newline.
    pub fn format_usage(&self) -> String {
        finish(&format!("\n{}\n", self.usage_block()))
    }

    /// `print_help`'s text.
    pub fn format_help(&self) -> String {
        let mut items = self.usage_block();
        items.push_str(&self.text_block(&self.description));
        items.push_str(&self.options_block());
        finish(&format!("\n{items}\n"))
    }

    /// `_format_usage`: `usage: prog [-h] …`, wrapped, and a blank line.
    fn usage_block(&self) -> String {
        let prefix = tr("usage: ", &[]);
        let prog = self.prog.clone();
        let parts: Vec<String> = self
            .actions
            .iter()
            .map(|action| match action.kind {
                Kind::Help | Kind::Flag => format!("[{}]", action.options[0]),
                Kind::Value(..) => {
                    format!("[{} {}]", action.options[0], Self::args_string(action))
                }
            })
            .collect();
        let mut usage = std::iter::once(prog.clone())
            .chain(parts.iter().cloned())
            .collect::<Vec<_>>()
            .join(" ");
        let text_width = self.width();
        if len(&prefix) + len(&usage) > text_width {
            let prog_len = len(&prog);
            let lines = if ((len(&prefix) + prog_len) as f64) <= 0.75 * text_width as f64 {
                let indent = " ".repeat((len(&prefix) + prog_len + 1).max(0) as usize);
                let all: Vec<String> = std::iter::once(prog.clone()).chain(parts).collect();
                get_lines(&all, &indent, Some(&prefix), text_width)
            } else {
                let indent = " ".repeat(len(&prefix).max(0) as usize);
                let mut lines = get_lines(&parts, &indent, None, text_width);
                if lines.len() > 1 {
                    lines = get_lines(&parts, &indent, None, text_width);
                }
                std::iter::once(prog.clone()).chain(lines).collect()
            };
            usage = lines.join("\n");
        }
        let rest = usage.strip_prefix(prog.as_str()).unwrap_or(&usage);
        format!("{prefix}{prog}{rest}\n\n")
    }

    /// `_format_text`: a paragraph filled at the width, and a blank line.
    fn text_block(&self, text: &str) -> String {
        let text_width = self.width().max(11);
        let text = collapse(text);
        format!("{}\n\n", wrap(&text, text_width).join("\n"))
    }

    /// The `options:` section: its heading and each option with its help.
    fn options_block(&self) -> String {
        let indent: i64 = 2;
        let width = self.width();
        let max_help_position = 24.min((width - 20).max(4));
        let action_max = self
            .actions
            .iter()
            .map(|action| len(&Self::invocation(action)) + indent)
            .max()
            .unwrap_or(0);
        let help_position = (action_max + 2).min(max_help_position);
        let help_width = (width - help_position).max(11);
        let action_width = help_position - indent - 2;
        let pad = |n: i64| " ".repeat(n.max(0) as usize);
        let mut items = String::new();
        for action in &self.actions {
            let header = Self::invocation(action);
            let help = action.help.as_deref().filter(|help| !help.is_empty());
            let Some(help) = help else {
                items.push_str(&format!("{}{header}\n", pad(indent)));
                continue;
            };
            let indent_first = if len(&header) <= action_width {
                let fill = pad(action_width - len(&header));
                items.push_str(&format!("{}{header}{fill}  ", pad(indent)));
                0
            } else {
                items.push_str(&format!("{}{header}\n", pad(indent)));
                help_position
            };
            if help.chars().all(py::py_isspace) {
                if indent_first == 0 {
                    items.push('\n');
                }
                continue;
            }
            let lines = wrap(&collapse(help), help_width);
            for (n, line) in lines.iter().enumerate() {
                let at = if n == 0 { indent_first } else { help_position };
                items.push_str(&format!("{}{line}\n", pad(at)));
            }
        }
        if items.is_empty() {
            return String::new();
        }
        let heading = percent(
            &tr("%(heading)s:", &[]),
            &[("heading", Fmt::S(&self.options_title))],
        );
        format!("\n{heading}\n{items}\n")
    }
}

fn ignored(action: &Action, arg: &str) -> Stop {
    let message = percent1r(&tr("ignored explicit argument %r", &[]), arg);
    Stop::Error(ArgumentError::of(action, message))
}

/// `type(text)` for argparse: `None` where Python raises `TypeError` or `ValueError`.
fn convert(ty: Type, text: &str) -> Option<Value> {
    match ty {
        Type::Str => Some(Value::Str(text.to_owned())),
        Type::Int => match py::py_int(text) {
            Ok(value) => Some(Value::Int(PyInt {
                text: value.to_string(),
                value: Some(value),
            })),
            Err(error) if error == py::INT_TOO_LARGE => Some(Value::Int(PyInt {
                text: int_text(text),
                value: None,
            })),
            Err(_) => None,
        },
        Type::Float => crate::pyfloat::py_float(text).ok().map(Value::Float),
    }
}

/// `str(int(text))` of a valid int literal that does not fit an `i64`: its sign and its digits,
/// as ASCII, without `_` or leading zeros.
pub fn int_text(text: &str) -> String {
    let body = text.trim_matches(char::is_whitespace);
    let negative = body.starts_with('-');
    let digits: String = body
        .chars()
        .filter_map(|c| py::py_decimal(c).and_then(|d| char::from_digit(d, 10)))
        .collect();
    let digits = digits.trim_start_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    if negative && digits != "0" {
        format!("-{digits}")
    } else {
        digits.to_owned()
    }
}

/// `_check_value`: the value must be one of the choices; else the error, with `difflib`'s
/// suggestion for a text.
fn check_choice(action: &Action, choices: &Choices, value: &Value) -> Result<(), ArgumentError> {
    let (found, text) = match (choices, value) {
        (Choices::None, _) => return Ok(()),
        (Choices::Ints(values), Value::Int(int)) => (
            int.value.is_some_and(|v| values.contains(&v)),
            int.text.clone(),
        ),
        (Choices::Strs(values), Value::Str(text)) => {
            (values.contains(&text.as_str()), text.clone())
        }
        (_, Value::Float(x)) => (false, py::float_repr(*x)),
        (_, other) => (false, format!("{other:?}")),
    };
    if found {
        return Ok(());
    }
    let texts = choices.texts().unwrap_or_default();
    let quoted: Vec<String> = texts.iter().map(|c| repr(c)).collect();
    let quoted = quoted.join(", ");
    let closest = match (choices, value) {
        (Choices::Strs(values), Value::Str(text)) => close_match(text, values),
        _ => None,
    };
    let message = match closest {
        Some(closest) => percent(
            &tr(
                "invalid choice: %(value)r, maybe you meant %(closest)r? (choose from %(choices)s)",
                &[],
            ),
            &[
                ("value", Fmt::R(&text)),
                ("closest", Fmt::R(closest)),
                ("choices", Fmt::S(&quoted)),
            ],
        ),
        None => percent(
            &tr("invalid choice: %(value)r (choose from %(choices)s)", &[]),
            &[("value", Fmt::R(&text)), ("choices", Fmt::S(&quoted))],
        ),
    };
    Err(ArgumentError::of(action, message))
}

// -- Python's %-formatting, for argparse's messages -------------------------------------------

/// A value for `%(name)s` (its text) or `%(name)r` (Python's `repr()` of a text).
#[derive(Clone, Copy)]
pub enum Fmt<'a> {
    S(&'a str),
    R(&'a str),
}

/// `fmt % {name: value}` for `%(name)s`, `%(name)r` and `%%`; a field it cannot fill stays.
pub fn percent(fmt: &str, values: &[(&str, Fmt<'_>)]) -> String {
    let mut out = String::with_capacity(fmt.len());
    let mut rest = fmt;
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(after) = rest.strip_prefix("%%") {
            out.push('%');
            rest = after;
            continue;
        }
        let field = rest.strip_prefix("%(").and_then(|inner| {
            let close = inner.find(')')?;
            let name = &inner[..close];
            let conversion = inner[close + 1..].chars().next()?;
            let (_, value) = values.iter().find(|(key, _)| *key == name)?;
            let text = match (conversion, value) {
                ('s', Fmt::S(text)) => (*text).to_owned(),
                ('s', Fmt::R(text)) => (*text).to_owned(),
                ('r', Fmt::S(text) | Fmt::R(text)) => repr(text),
                _ => return None,
            };
            Some((text, 2 + close + 1 + conversion.len_utf8()))
        });
        match field {
            Some((text, used)) => {
                out.push_str(&text);
                rest = &rest[used..];
            }
            None => {
                out.push('%');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `fmt % text` for a format with one `%s`.
fn percent1(fmt: &str, text: &str) -> String {
    fmt.replacen("%s", text, 1)
}

/// `fmt % text` for a format with one `%r`.
fn percent1r(fmt: &str, text: &str) -> String {
    fmt.replacen("%r", &repr(text), 1)
}

// -- HelpFormatter's helpers --------------------------------------------------------------

/// `len()` of a text: its code points.
fn len(text: &str) -> i64 {
    text.chars().count() as i64
}

/// `format_help`'s last step: runs of 3 or more newlines become 2, the text is stripped of
/// newlines at both ends and ends with one.
fn finish(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut newlines = 0;
    for c in text.chars() {
        if c == '\n' {
            newlines += 1;
            continue;
        }
        out.push_str(&"\n".repeat(newlines.min(if newlines >= 3 { 2 } else { newlines })));
        newlines = 0;
        out.push(c);
    }
    let out = out.trim_start_matches('\n');
    format!("{out}\n")
}

/// The usage's `get_lines`: parts joined by spaces, a new line when the next one would pass the
/// width; the first line without its indent when a prefix leads it.
fn get_lines(parts: &[String], indent: &str, prefix: Option<&str>, text_width: i64) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line: Vec<&str> = Vec::new();
    let indent_len = len(indent);
    let mut line_len = prefix.map_or(indent_len - 1, |prefix| len(prefix) - 1);
    for part in parts {
        let part_len = len(part);
        if line_len + 1 + part_len > text_width && !line.is_empty() {
            lines.push(format!("{indent}{}", line.join(" ")));
            line.clear();
            line_len = indent_len - 1;
        }
        line.push(part);
        line_len += part_len + 1;
    }
    if !line.is_empty() {
        lines.push(format!("{indent}{}", line.join(" ")));
    }
    if prefix.is_some()
        && let Some(first) = lines.first_mut()
    {
        *first = first.chars().skip(indent_len as usize).collect();
    }
    lines
}

/// `_whitespace_matcher.sub(' ', text).strip()`: runs of ASCII whitespace as one space, then
/// Python's whitespace stripped from both ends.
fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c') {
            space = true;
        } else {
            if space {
                out.push(' ');
                space = false;
            }
            out.push(c);
        }
    }
    if space {
        out.push(' ');
    }
    out.trim_matches(py::py_isspace).to_owned()
}

/// `\w` of Python's `re` (Unicode): letters, digits and numbers, and `_`.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `[^\d\W]`: a word char that is not a decimal digit.
fn is_letter(c: char) -> bool {
    is_word(c) && py::py_decimal(c).is_none()
}

/// `[\w!"'&.,?]`.
fn is_word_punct(c: char) -> bool {
    is_word(c) || "!\"'&.,?".contains(c)
}

/// textwrap's whitespace (`'\t\n\x0b\x0c\r '`).
fn is_wrap_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\x0b' | '\x0c' | '\r' | ' ')
}

/// `TextWrapper._split`: the chunks of `wordsep_re` (whitespace runs, words split after their
/// hyphens as textwrap allows, em-dashes), in order.
fn chunks(text: &[char]) -> Vec<String> {
    let n = text.len();
    let at = |i: usize| text.get(i).copied();
    let letter_at = |i: usize| at(i).is_some_and(is_letter);
    // `(?=-{2,}\w)` at i
    let dashes_then_word = |i: usize| {
        let run = text[i.min(n)..].iter().take_while(|&&c| c == '-').count();
        run >= 2 && at(i + run).is_some_and(is_word)
    };
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < n {
        let start = pos;
        if is_wrap_space(text[pos]) {
            while pos < n && is_wrap_space(text[pos]) {
                pos += 1;
            }
        } else if pos > 0 && is_word_punct(text[pos - 1]) && dashes_then_word(pos) {
            while pos < n && text[pos] == '-' {
                pos += 1;
            }
        } else {
            let mut end = pos + 1;
            loop {
                // hyphenated word: `-(?:(?<=lt{2}-)|(?<=lt-lt-))(?=lt-?lt)`
                if at(end) == Some('-') {
                    let behind = (end >= 2 && letter_at(end - 2) && letter_at(end - 1))
                        || (end >= 3
                            && letter_at(end - 3)
                            && at(end - 2) == Some('-')
                            && letter_at(end - 1));
                    let ahead = letter_at(end + 1)
                        && (letter_at(end + 2) || (at(end + 2) == Some('-') && letter_at(end + 3)));
                    if behind && ahead {
                        end += 1;
                        break;
                    }
                }
                if end >= n || is_wrap_space(text[end]) {
                    break;
                }
                if is_word_punct(text[end - 1]) && dashes_then_word(end) {
                    break;
                }
                end += 1;
            }
            pos = end;
        }
        out.push(text[start..pos].iter().collect());
    }
    out
}

/// `str.expandtabs(8)`: each tab as the spaces up to the next multiple of 8 of its column.
fn expand_tabs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut column = 0;
    for c in text.chars() {
        match c {
            '\t' => {
                let spaces = 8 - column % 8;
                out.extend(std::iter::repeat_n(' ', spaces));
                column += spaces;
            }
            '\n' | '\r' => {
                out.push(c);
                column = 0;
            }
            _ => {
                out.push(c);
                column += 1;
            }
        }
    }
    out
}

/// `textwrap.wrap(text, width)` with its defaults (tabs expanded, whitespace as spaces, long
/// words broken, and on hyphens).
pub fn wrap(text: &str, width: i64) -> Vec<String> {
    let text: Vec<char> = expand_tabs(text)
        .chars()
        .map(|c| if is_wrap_space(c) { ' ' } else { c })
        .collect();
    let mut chunks = chunks(&text);
    chunks.reverse();
    let blank = |chunk: &str| chunk.chars().all(py::py_isspace);
    let mut lines: Vec<String> = Vec::new();
    while !chunks.is_empty() {
        let mut line: Vec<String> = Vec::new();
        let mut line_len = 0;
        if chunks.last().is_some_and(|c| blank(c)) && !lines.is_empty() {
            chunks.pop();
        }
        while let Some(chunk) = chunks.last() {
            let l = len(chunk);
            if line_len + l <= width {
                line_len += l;
                line.extend(chunks.pop());
            } else {
                break;
            }
        }
        if chunks.last().is_some_and(|c| len(c) > width) {
            let space_left = if width < 1 { 1 } else { width - line_len };
            if space_left > 0
                && let Some(chunk) = chunks.pop()
            {
                let chars: Vec<char> = chunk.chars().collect();
                let mut end = space_left as usize;
                if chars.len() > end {
                    let hyphen = chars[..end].iter().rposition(|&c| c == '-');
                    if let Some(h) =
                        hyphen.filter(|&h| h > 0 && chars[..h].iter().any(|&c| c != '-'))
                    {
                        end = h + 1;
                    }
                }
                let end = end.min(chars.len());
                line.push(chars[..end].iter().collect());
                chunks.push(chars[end..].iter().collect());
            }
        }
        if line.last().is_some_and(|c| blank(c)) {
            line.pop();
        }
        if !line.is_empty() {
            lines.push(line.concat());
        }
    }
    lines
}

// -- difflib ------------------------------------------------------------------------------

/// `difflib.get_close_matches(word, possibilities, 1)`: the best possibility whose ratio is at
/// least 0.6 (on a tie, the greater text), or none.
fn close_match(word: &str, possibilities: &[&'static str]) -> Option<&'static str> {
    let b: Vec<char> = word.chars().collect();
    let matcher = Matcher::new(&b);
    let mut best: Option<(f64, &'static str)> = None;
    for &x in possibilities {
        let a: Vec<char> = x.chars().collect();
        let total = (a.len() + b.len()) as f64;
        let ratio = |matches: usize| {
            if total > 0.0 {
                2.0 * matches as f64 / total
            } else {
                1.0
            }
        };
        if ratio(a.len().min(b.len())) < 0.6 || ratio(quick_matches(&a, &b)) < 0.6 {
            continue;
        }
        let score = ratio(matcher.matches(&a));
        if score >= 0.6 && best.is_none_or(|(s, t)| (score, x) > (s, t)) {
            best = Some((score, x));
        }
    }
    best.map(|(_, x)| x)
}

/// `quick_ratio`'s count: the chars `a` and `b` have in common, as multisets.
fn quick_matches(a: &[char], b: &[char]) -> usize {
    let mut left: Vec<char> = b.to_vec();
    let mut count = 0;
    for c in a {
        if let Some(at) = left.iter().position(|x| x == c) {
            left.swap_remove(at);
            count += 1;
        }
    }
    count
}

/// `SequenceMatcher` with `b` fixed, no junk, and its `autojunk` of popular chars.
struct Matcher<'b> {
    b: &'b [char],
    /// `b2j`: where each char of `b` is, popular ones left out.
    b2j: Vec<(char, Vec<usize>)>,
}

impl<'b> Matcher<'b> {
    fn new(b: &'b [char]) -> Self {
        let mut b2j: Vec<(char, Vec<usize>)> = Vec::new();
        for (j, &c) in b.iter().enumerate() {
            match b2j.iter_mut().find(|(key, _)| *key == c) {
                Some((_, places)) => places.push(j),
                None => b2j.push((c, vec![j])),
            }
        }
        if b.len() >= 200 {
            let ntest = b.len() / 100 + 1;
            b2j.retain(|(_, places)| places.len() <= ntest);
        }
        Matcher { b, b2j }
    }

    fn places(&self, c: char) -> &[usize] {
        self.b2j
            .iter()
            .find(|(key, _)| *key == c)
            .map_or(&[], |(_, places)| places)
    }

    /// `find_longest_match(alo, ahi, blo, bhi)`.
    fn longest(
        &self,
        a: &[char],
        alo: usize,
        ahi: usize,
        blo: usize,
        bhi: usize,
    ) -> (usize, usize, usize) {
        let b = self.b;
        let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0);
        let mut j2len: Vec<(usize, usize)> = Vec::new();
        for (i, &c) in a.iter().enumerate().take(ahi).skip(alo) {
            let mut next: Vec<(usize, usize)> = Vec::new();
            for &j in self.places(c) {
                if j < blo {
                    continue;
                }
                if j >= bhi {
                    break;
                }
                let before = j
                    .checked_sub(1)
                    .and_then(|p| j2len.iter().find(|(key, _)| *key == p))
                    .map_or(0, |(_, k)| *k);
                let k = before + 1;
                next.push((j, k));
                if k > bestsize {
                    besti = i + 1 - k;
                    bestj = j + 1 - k;
                    bestsize = k;
                }
            }
            j2len = next;
        }
        while besti > alo && bestj > blo && a[besti - 1] == b[bestj - 1] {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi
            && bestj + bestsize < bhi
            && a[besti + bestsize] == b[bestj + bestsize]
        {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }

    /// The sum of `get_matching_blocks`' sizes.
    fn matches(&self, a: &[char]) -> usize {
        let mut queue = vec![(0, a.len(), 0, self.b.len())];
        let mut total = 0;
        while let Some((alo, ahi, blo, bhi)) = queue.pop() {
            let (i, j, k) = self.longest(a, alo, ahi, blo, bhi);
            if k > 0 {
                total += k;
                if alo < i && blo < j {
                    queue.push((alo, i, blo, j));
                }
                if i + k < ahi && j + k < bhi {
                    queue.push((i + k, ahi, j + k, bhi));
                }
            }
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textwrap_splits_after_hyphens_between_letters() {
        let text: Vec<char> = "with --mgmt-ip (default) self-made x--y".chars().collect();
        assert_eq!(
            chunks(&text),
            [
                "with",
                " ",
                "--mgmt-",
                "ip",
                " ",
                "(default)",
                " ",
                "self-",
                "made",
                " ",
                "x",
                "--",
                "y"
            ]
        );
    }

    #[test]
    fn percent_formats_named_fields_and_keeps_the_rest() {
        assert_eq!(
            percent(
                "a %(x)s b %(y)r c %% %(z)s %d",
                &[("x", Fmt::S("1")), ("y", Fmt::S("it's"))]
            ),
            "a 1 b \"it's\" c % %(z)s %d"
        );
    }

    #[test]
    fn close_match_follows_difflib() {
        assert_eq!(close_match("brdge", &["bridge", "router"]), Some("bridge"));
        assert_eq!(close_match("esp", &["en", "es"]), Some("es"));
        assert_eq!(close_match("foo", &["bridge", "router"]), None);
        assert_eq!(close_match("e", &["en", "es"]), Some("es"));
    }

    #[test]
    fn int_text_is_python_str_of_int() {
        assert_eq!(int_text(" -000_123 "), "-123");
        assert_eq!(int_text("\u{661}\u{662}"), "12");
        assert_eq!(int_text("-0"), "0");
    }
}
