//! A request and its answer as Python's `http.server` (3.15) and the simulator's `Handler` read
//! and write them (`server.py:21-84`): the request head (`parse_request`, `http.client`'s header
//! lines and `email`'s compat32 parsing), the path and query (`urlsplit`, `parse_qsl`), the
//! session cookie (`SimpleCookie`), the body (`multipart/form-data` or a query string, whatever
//! its type), and the answers of `_send` and `send_error`.
//!
//! The head is parsed here rather than with httparse: `http.server` answers request lines that
//! httparse rejects (HTTP/0.9, extra words, other versions) with its own errors, and keeps the
//! trailing whitespace of a header value, which httparse trims and `X-CSRF-ID`'s comparison
//! sees.

use std::io::{self, BufRead, Read};

use airos_tui_core_i18n::port::repr::repr;
use airos_tui_sim_data::port::py;
use serde_json::Value;

/// `http.client._MAXLINE`: the longest request or header line.
const MAXLINE: u64 = 65536;
/// `http.client._MAXHEADERS`.
const MAXHEADERS: usize = 100;

/// `server_version`, without the Python version `http.server` adds (the recordings take it as
/// a wildcard; E01's slicing).
pub const SERVER: &str = "lighttpd";

/// A request head that `parse_request` accepted.
#[derive(Clone, Debug, Default)]
pub struct Head {
    /// The request line, decoded as latin-1, without its line ending.
    pub requestline: String,
    pub command: String,
    /// The target, with a leading `//` reduced to `/`.
    pub path: String,
    /// `request_version`: `HTTP/1.1`, …, or `HTTP/0.9` for a line of two words.
    pub version: String,
    /// Every header, in order, its name as sent (`email`'s compat32 values).
    pub headers: Vec<(String, String)>,
}

impl Head {
    /// `self.headers.get(name)`: the first header of that name, in any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    pub fn http09(&self) -> bool {
        self.version == "HTTP/0.9"
    }
}

/// What reading a request head gave.
#[derive(Debug)]
pub enum Read0 {
    /// No request line (the client closed), or a blank one: nothing is answered.
    Nothing,
    /// `send_error` with `(code, message, explain)`; the head as far as it was read.
    Error(Head, u16, Option<String>, Option<String>),
    Ok(Head),
}

/// `readline(65537)`: a line, its `\n` included, of at most that many bytes.
fn readline(reader: &mut impl BufRead) -> io::Result<Vec<u8>> {
    let mut line = Vec::new();
    reader.take(MAXLINE + 1).read_until(b'\n', &mut line)?;
    Ok(line)
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

/// `handle_one_request` up to the method: the request line, `parse_request` and the headers.
pub fn read_head(reader: &mut impl BufRead) -> io::Result<Read0> {
    let raw = readline(reader)?;
    if raw.len() as u64 > MAXLINE {
        return Ok(Read0::Error(Head::default(), 414, None, None));
    }
    if raw.is_empty() {
        return Ok(Read0::Nothing);
    }
    let requestline = latin1(&raw).trim_end_matches(['\r', '\n']).to_owned();
    let mut head = Head {
        requestline: requestline.clone(),
        version: "HTTP/0.9".to_owned(),
        ..Head::default()
    };
    let words: Vec<&str> = requestline
        .split(py::py_isspace)
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        return Ok(Read0::Nothing);
    }
    if words.len() >= 3 {
        let version = words[words.len() - 1];
        let Some(number) = version_number(version) else {
            head.version = String::new();
            let message = format!("Bad request version ({})", repr(version));
            return Ok(Read0::Error(head, 400, Some(message), None));
        };
        head.version = version.to_owned();
        if number.0 >= 2 {
            let base = version.split_once('/').map_or("", |(_, base)| base);
            let message = format!("Invalid HTTP version ({base})");
            return Ok(Read0::Error(head, 505, Some(message), None));
        }
    }
    if !(2..=3).contains(&words.len()) {
        head.version = String::new();
        let message = format!("Bad request syntax ({})", repr(&requestline));
        return Ok(Read0::Error(head, 400, Some(message), None));
    }
    let (command, path) = (words[0], words[1]);
    if words.len() == 2 && command != "GET" {
        head.version = String::new();
        let message = format!("Bad HTTP/0.9 request type ({})", repr(command));
        return Ok(Read0::Error(head, 400, Some(message), None));
    }
    head.command = command.to_owned();
    head.path = if path.starts_with("//") {
        format!("/{}", path.trim_start_matches('/'))
    } else {
        path.to_owned()
    };
    if head.http09() {
        return Ok(Read0::Ok(head));
    }
    let mut lines = Vec::new();
    loop {
        let line = readline(reader)?;
        if line.len() as u64 > MAXLINE {
            let explain = format!("got more than {MAXLINE} bytes when reading header line");
            return Ok(Read0::Error(
                head,
                431,
                Some("Line too long".to_owned()),
                Some(explain),
            ));
        }
        if matches!(line.as_slice(), b"\r\n" | b"\n" | b"") {
            break;
        }
        lines.push(line);
        if lines.len() > MAXHEADERS {
            let explain = format!("got more than {MAXHEADERS} headers");
            return Ok(Read0::Error(
                head,
                431,
                Some("Too many headers".to_owned()),
                Some(explain),
            ));
        }
    }
    head.headers = parse_headers(&latin1(&lines.concat()));
    Ok(Read0::Ok(head))
}

/// `parse_request`'s check of a version: `HTTP/` then two runs of at most 10 digits joined by
/// one `.`; their values. A latin-1 superscript passes `isdigit` but not `int()`, which raises:
/// the same 400 either way.
fn version_number(version: &str) -> Option<(u64, u64)> {
    let base = version.strip_prefix("HTTP/")?;
    let (major, minor) = base.split_once('.')?;
    let number = |part: &str| {
        let digits: Option<Vec<u32>> = part.chars().map(py::py_decimal).collect();
        let digits = digits.filter(|d| !d.is_empty() && d.len() <= 10)?;
        Some(digits.iter().fold(0_u64, |n, &d| n * 10 + u64::from(d)))
    };
    if minor.contains('.') {
        return None;
    }
    Some((number(major)?, number(minor)?))
}

/// Lines with universal newlines (`\r\n`, `\r`, `\n`), each with its ending.
fn split_lines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' if bytes.get(i + 1) == Some(&b'\n') => {
                lines.push(&text[start..i + 2]);
                i += 2;
                start = i;
            }
            b'\r' | b'\n' => {
                lines.push(&text[start..=i]);
                i += 1;
                start = i;
            }
            _ => i += 1,
        }
    }
    if start < bytes.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// `headerRE`: `From `, a field name (chars `!` to `~` but `:`) and `:`, or a continuation.
fn header_line(line: &str) -> bool {
    if line.starts_with("From ") || line.starts_with([' ', '\t']) {
        return true;
    }
    let name_end = line
        .find(|c: char| !(('!'..='~').contains(&c) && c != ':'))
        .unwrap_or(line.len());
    line[name_end..].starts_with(':')
}

/// `email`'s compat32 header parsing of a block of header lines: `(name, value)` in order, a
/// value with the whitespace after its colon and its final line ending stripped, folded lines
/// joined as they came. Parsing stops at the first line that is not a header.
pub fn parse_headers(text: &str) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    for line in split_lines(text) {
        if !header_line(line) {
            break;
        }
        lines.push(line);
    }
    let mut headers = Vec::new();
    let mut last: Vec<&str> = Vec::new();
    let flush = |last: &mut Vec<&str>, headers: &mut Vec<(String, String)>| {
        if let Some((first, rest)) = last.split_first()
            && let Some((name, value)) = first.split_once(':')
        {
            let mut value = value.to_owned();
            for line in rest {
                value.push_str(line);
            }
            let value = value.trim_start_matches([' ', '\t', '\r', '\n']);
            headers.push((
                name.to_owned(),
                value.trim_end_matches(['\r', '\n']).to_owned(),
            ));
        }
        last.clear();
    };
    for (n, line) in lines.iter().enumerate() {
        if line.starts_with([' ', '\t']) {
            if !last.is_empty() {
                last.push(line);
            }
            continue;
        }
        flush(&mut last, &mut headers);
        if line.starts_with("From ") {
            if n == 0 {
                continue;
            } else if n == lines.len() - 1 {
                return headers;
            }
            continue;
        }
        if line.starts_with(':') {
            continue;
        }
        last.push(line);
    }
    flush(&mut last, &mut headers);
    headers
}

// -- path, query, form ----------------------------------------------------------------------

/// `urlsplit(target)`'s path and query; `Err` where Python raises `ValueError`.
pub fn urlsplit(target: &str) -> Result<(String, String), String> {
    let url = target.trim_start_matches(|c: char| c <= ' ');
    let mut url: String = url
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    if let Some(colon) = url.find(':')
        && colon > 0
        && url.starts_with(|c: char| c.is_ascii_alphabetic())
        && url[..colon]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    {
        url = url[colon + 1..].to_owned();
    }
    if url.starts_with("//") {
        let end = url[2..]
            .find(['/', '?', '#'])
            .map_or(url.len(), |at| at + 2);
        let netloc = &url[2..end];
        if netloc.contains('[') != netloc.contains(']') {
            return Err("ValueError: Invalid IPv6 URL".to_owned());
        }
        if netloc.contains('[') {
            check_bracketed_netloc(netloc)?;
        }
        url = url[end..].to_owned();
    }
    if let Some(hash) = url.find('#') {
        url.truncate(hash);
    }
    Ok(match url.split_once('?') {
        Some((path, query)) => (path.to_owned(), query.to_owned()),
        None => (url, String::new()),
    })
}

/// `_check_bracketed_netloc`: what may surround a bracketed host, and the host itself
/// (`_check_bracketed_host`: an IPvFuture, or an IPv6 address, not an IPv4 one).
fn check_bracketed_netloc(netloc: &str) -> Result<(), String> {
    let error = |text: &str| Err(format!("ValueError: {text}"));
    let host_port = netloc.rsplit_once('@').map_or(netloc, |(_, rest)| rest);
    let host = match host_port.split_once('[') {
        Some((before, bracketed)) => {
            if !before.is_empty() {
                return error("Invalid IPv6 URL");
            }
            let (host, port) = bracketed.split_once(']').unwrap_or((bracketed, ""));
            if !port.is_empty() && !port.starts_with(':') {
                return error("Invalid IPv6 URL");
            }
            host
        }
        None => host_port
            .split_once(':')
            .map_or(host_port, |(host, _)| host),
    };
    if let Some(future) = host.strip_prefix(['v', 'V']) {
        let valid = future.split_once('.').is_some_and(|(hex, rest)| {
            !hex.is_empty()
                && hex.chars().all(|c| c.is_ascii_hexdigit())
                && !rest.is_empty()
                && !rest.contains('\n')
        });
        return if valid {
            Ok(())
        } else {
            error("IPvFuture address is invalid")
        };
    }
    if host.parse::<std::net::Ipv4Addr>().is_ok() {
        return error("An IPv4 address cannot be in brackets");
    }
    let (address, scope) = match host.split_once('%') {
        Some((address, scope)) => (address, Some(scope)),
        None => (host, None),
    };
    let scoped = scope.is_none_or(|scope| !scope.is_empty() && !scope.contains('%'));
    if scoped && address.parse::<std::net::Ipv6Addr>().is_ok() {
        Ok(())
    } else {
        error(&format!(
            "{} does not appear to be an IPv4 or IPv6 address",
            repr(host)
        ))
    }
}

/// `unquote_plus(text)` with UTF-8 and `replace`.
pub fn unquote_plus(text: &str) -> String {
    let text = text.replace('+', " ");
    if !text.contains('%') {
        return text;
    }
    // ASCII runs are percent-decoded as UTF-8 each on its own; other chars pass as they are
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        if !run.is_empty() {
            out.push_str(&String::from_utf8_lossy(&unquote_to_bytes(run)));
            run.clear();
        }
    };
    for c in text.chars() {
        if c.is_ascii() {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

/// `unquote_to_bytes`: each `%` and two hex digits as that byte; any other `%` as it is.
fn unquote_to_bytes(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = bytes.get(i + 1..i + 3)
            && let Ok(hex) = std::str::from_utf8(hex)
            && hex.chars().all(|c| c.is_ascii_hexdigit())
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

/// `parse_qsl(text, keep_blank_values=True)`.
pub fn parse_qsl(text: &str) -> Vec<(String, String)> {
    text.split('&')
        .filter(|field| !field.is_empty())
        .map(|field| {
            let (name, value) = field.split_once('=').unwrap_or((field, ""));
            (unquote_plus(name), unquote_plus(value))
        })
        .collect()
}

/// A form's field or a file: `None` names a part whose `name` parameter is missing.
pub type Field = (Option<String>, String);

/// A multipart part with a filename.
#[derive(Clone, Debug)]
pub struct File {
    pub name: Option<String>,
    pub filename: String,
    pub content_type: String,
    pub data: Vec<u8>,
}

/// `_parse_body`'s form and files from a body already read: the parts of a
/// `multipart/form-data` one (a case-sensitive prefix of `Content-Type`), or any other non-empty
/// body as a query string, whatever its type.
pub fn parse_body(ctype: &str, raw: &[u8]) -> (Vec<Field>, Vec<File>) {
    if ctype.starts_with("multipart/form-data") {
        return multipart(ctype, raw);
    }
    if raw.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let fields = parse_qsl(&String::from_utf8_lossy(raw));
    (
        fields.into_iter().map(|(k, v)| (Some(k), v)).collect(),
        Vec::new(),
    )
}

/// `dict(fields)`: the value of a name's last field.
pub fn lookup<'a>(fields: &'a [Field], name: &str) -> Option<&'a str> {
    fields
        .iter()
        .rev()
        .find(|(key, _)| key.as_deref() == Some(name))
        .map(|(_, value)| value.as_str())
}

/// The characters that end a MIME parameter's value without quotes (`EXTENDED_ATTRIBUTE_ENDS` of
/// `email._header_value_parser`); its name ends at a `%` too (`ATTRIBUTE_ENDS`).
const VALUE_ENDS: &[u8] = b"\t \"()*',/:;<=>?@[\\]";

/// A MIME header's value as `email`'s default policy gives it to `get_param`: the text of the
/// header that it parses (`parse_content_type_header`, `parse_content_disposition_header`), in
/// which only the parameters that it understood are left, each between quotes. What comes before
/// them stays, its comments and quoted texts written again. The text is decoded as UTF-8 at the
/// end (`_sanitize`). RFC 2231's `name*=` and encoded words are not decoded.
fn mime_header(value: &[u8]) -> String {
    let mut value = value.to_vec();
    value.retain(|c| !matches!(c, b'\r' | b'\n'));
    let mut rest = value.as_slice();
    let mut out = up_to_semicolon(&mut rest);
    if !rest.is_empty() {
        out.push(b';');
    }
    let mut names: Vec<Vec<u8>> = Vec::new();
    while let Some(after) = rest.strip_prefix(b";") {
        rest = after;
        let mut param = after;
        if let Some((name, value)) = mime_param(&mut param) {
            rest = param;
            if !names.contains(&name) {
                out.extend(if names.is_empty() { &b" "[..] } else { b"; " });
                out.extend(&name);
                if !value.is_empty() {
                    out.push(b'=');
                    out.extend(quote_string(&value));
                }
                names.push(name);
            }
        }
        up_to_semicolon(&mut rest); // (what follows a value, or no parameter at all)
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `get_parameter`: a name and its value, with white space and comments around either, or a bare
/// name, whose value is empty; `None` for anything else.
fn mime_param(rest: &mut &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    skip_cfws(rest);
    let name = run(rest, |c| c != b'%' && !VALUE_ENDS.contains(&c))?;
    let name = strip_bytes(name).to_vec();
    skip_cfws(rest);
    if matches!(rest.first(), None | Some(b';')) {
        return Some((name, Vec::new()));
    }
    *rest = rest.strip_prefix(b"=")?;
    skip_cfws(rest);
    let mut value = Vec::new();
    if rest.first() != Some(&b'\'') {
        value = mime_value(rest)?;
    }
    // RFC 2231's `charset'language'value`, which Python reads also in a name with no `*`
    if let Some(after) = rest.strip_prefix(b"'") {
        *rest = after;
        if rest.first() != Some(&b'\'') {
            run(rest, |c| c != b'%' && !VALUE_ENDS.contains(&c))?;
        }
        *rest = rest.strip_prefix(b"'")?;
        value = mime_value(rest)?;
    }
    Some((name, value))
}

/// `get_value`: a quoted text or a run of characters, with white space and comments around it.
fn mime_value(rest: &mut &[u8]) -> Option<Vec<u8>> {
    skip_cfws(rest);
    let value = if rest.first() == Some(&b'"') {
        quoted(rest)
    } else {
        run(rest, |c| !VALUE_ENDS.contains(&c))?.to_vec()
    };
    skip_cfws(rest);
    Some(value)
}

/// The characters at the start of `rest` that `takes` takes, at least one.
fn run<'a>(rest: &mut &'a [u8], takes: impl Fn(u8) -> bool) -> Option<&'a [u8]> {
    let end = rest.iter().take_while(|&&c| takes(c)).count();
    let (found, after) = rest.split_at(end);
    *rest = after;
    Some(found).filter(|found| !found.is_empty())
}

/// `get_cfws`: white space and comments. White space starts at a space or a tab, and then it is
/// whatever `str.lstrip()` takes.
fn skip_cfws(rest: &mut &[u8]) {
    loop {
        match rest.first() {
            Some(b' ' | b'\t') => {
                run(rest, ascii_isspace);
            }
            Some(b'(') => {
                comment(rest);
            }
            _ => return,
        }
    }
}

/// `str.isspace()` of a header's raw byte: those past ASCII are none (they are surrogates there).
fn ascii_isspace(c: u8) -> bool {
    c.is_ascii() && py::py_isspace(char::from(c))
}

/// `str.strip()` of a header's raw bytes.
fn strip_bytes(mut bytes: &[u8]) -> &[u8] {
    while let Some((_, inner)) = bytes.split_first().filter(|(c, _)| ascii_isspace(**c)) {
        bytes = inner;
    }
    while let Some((_, inner)) = bytes.split_last().filter(|(c, _)| ascii_isspace(**c)) {
        bytes = inner;
    }
    bytes
}

/// What comes up to the first `;` that is in no quoted text and no comment, these written again.
fn up_to_semicolon(rest: &mut &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some((&c, after)) = rest.split_first() {
        match c {
            b';' => break,
            b'"' => out.extend(quote_string(&quoted(rest))),
            b'(' => out.extend(comment(rest)),
            _ => {
                out.push(c);
                *rest = after;
            }
        }
    }
    out
}

/// `get_bare_quoted_string`: the content of the quoted text that `rest` starts with. A backslash
/// goes and the character after it stays; one that nothing closes goes up to the end.
fn quoted(rest: &mut &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 1;
    while let Some(&c) = rest.get(at) {
        at += 1;
        match c {
            b'"' => break,
            b'\\' => {
                out.extend(rest.get(at));
                at += 1;
            }
            _ => out.push(c),
        }
    }
    *rest = rest.get(at..).unwrap_or_default();
    out
}

/// `quote_string(content)`.
fn quote_string(content: &[u8]) -> Vec<u8> {
    let mut out = vec![b'"'];
    for &c in content {
        if matches!(c, b'"' | b'\\') {
            out.push(b'\\');
        }
        out.push(c);
    }
    out.push(b'"');
    out
}

/// `get_comment`: the comment that `rest` starts with and those in it, written again, with the
/// parentheses that nothing closes closed at the end.
fn comment(rest: &mut &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut at, mut depth) = (0, 0_usize);
    while let Some(&c) = rest.get(at) {
        at += 1;
        match c {
            b'\\' => {
                if let Some(&c) = rest.get(at) {
                    if matches!(c, b'(' | b')' | b'\\') {
                        out.push(b'\\');
                    }
                    out.push(c);
                }
                at += 1;
                continue;
            }
            b'(' => depth += 1,
            b')' => depth -= 1, // (it starts at a parenthesis, and ends at the one that closes it)
            _ => {}
        }
        out.push(c);
        if depth == 0 {
            break;
        }
    }
    out.extend(std::iter::repeat_n(b')', depth));
    *rest = rest.get(at..).unwrap_or_default();
    out
}

/// `email.message._parseparam`: a header's main value, then its `name=value` parameters, the
/// names lower-cased.
fn params(value: &str) -> Vec<String> {
    let mut s = format!(";{value}");
    let mut list = Vec::new();
    while let Some(rest) = s.strip_prefix(';') {
        let rest = rest.to_owned();
        let quotes = |end: usize| {
            (rest[..end].matches('"').count() - rest[..end].matches("\\\"").count()) % 2 == 1
        };
        let mut end = rest.find(';');
        while let Some(at) = end.filter(|&at| at > 0 && quotes(at)) {
            end = rest[at + 1..].find(';').map(|next| at + 1 + next);
        }
        let end = end.unwrap_or(rest.len());
        let mut field = rest[..end].to_owned();
        if let Some((name, value)) = field.split_once('=') {
            let (name, value) = (strip(name).to_lowercase(), strip(value).to_owned());
            field = format!("{name}={value}");
        }
        list.push(strip(&field).to_owned());
        s = rest[end..].to_owned();
    }
    list
}

/// `str.strip()`.
fn strip(text: &str) -> &str {
    text.trim_matches(py::py_isspace)
}

/// `Message.get_param(name, header=...)`: the first parameter of that name (the main value
/// counts as one, with no value), unquoted.
fn param(value: &str, name: &str) -> Option<String> {
    params(value).into_iter().find_map(|field| {
        let (key, value) = field.split_once('=').unwrap_or((&field, ""));
        let (key, value) = (strip(key), strip(value));
        key.eq_ignore_ascii_case(name).then(|| unquote_param(value))
    })
}

/// `email.utils.unquote`.
fn unquote_param(value: &str) -> String {
    if value.len() > 1 {
        if let Some(inner) = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
            return inner.replace("\\\\", "\\").replace("\\\"", "\"");
        }
        if let Some(inner) = value.strip_prefix('<').and_then(|v| v.strip_suffix('>')) {
            return inner.to_owned();
        }
    }
    value.to_owned()
}

/// `get_content_type()` of a header's text: `maintype/subtype` lower-cased, `text/plain` when it
/// is not one.
fn content_type(value: Option<&str>) -> String {
    let Some(value) = value else {
        return "text/plain".to_owned();
    };
    let main = value.split(';').next().unwrap_or("").to_lowercase();
    let main = strip(&main);
    if main.matches('/').count() == 1 {
        main.to_owned()
    } else {
        "text/plain".to_owned()
    }
}

/// The bytes' lines with universal newlines, each with its ending.
fn byte_lines(bytes: &[u8]) -> Vec<&[u8]> {
    let mut lines = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < bytes.len() {
        let end = match bytes[i] {
            b'\r' if bytes.get(i + 1) == Some(&b'\n') => i + 2,
            b'\r' | b'\n' => i + 1,
            _ => {
                i += 1;
                continue;
            }
        };
        lines.push(&bytes[start..end]);
        start = end;
        i = end;
    }
    if start < bytes.len() {
        lines.push(&bytes[start..]);
    }
    lines
}

/// Whether a line is the boundary (`--B`, `--B--` when `close`), with spaces or tabs and a line
/// ending after it.
fn boundary_line(line: &[u8], boundary: &[u8]) -> Option<bool> {
    let rest = line.strip_prefix(b"--")?.strip_prefix(boundary)?;
    let (close, rest) = match rest.strip_prefix(b"--") {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    let rest: &[u8] = &rest[rest
        .iter()
        .take_while(|&&b| b == b' ' || b == b'\t')
        .count()..];
    matches!(rest, b"" | b"\r\n" | b"\r" | b"\n").then_some(close)
}

/// The parts of a `multipart/form-data` body as `email`'s parser splits them: a part's
/// payload is the raw bytes between its headers and the next boundary, its last line ending
/// left out. Transfer encodings, RFC 2231 parameters, encoded words and nested multiparts are not
/// decoded.
fn multipart(ctype: &str, raw: &[u8]) -> (Vec<Field>, Vec<File>) {
    let (mut fields, mut files) = (Vec::new(), Vec::new());
    let ctype = mime_header(ctype.as_bytes()); // (`ctype.encode()`)
    if !content_type(Some(&ctype)).starts_with("multipart/") {
        return (fields, files);
    }
    // `get_boundary()`; one that is not ASCII equals no line, whose bytes are surrogates there
    let boundary = param(&ctype, "boundary")
        .map(|b| {
            unquote_param(&b)
                .trim_end_matches(py::py_isspace)
                .to_owned()
        })
        .filter(|b| b.is_ascii());
    let Some(boundary) = boundary else {
        return (fields, files);
    };
    let boundary = boundary.as_bytes();
    let lines = byte_lines(raw);
    let mut parts: Vec<&[&[u8]]> = Vec::new();
    let mut i = 0;
    // feedparser: the preamble; then at each separator, the boundary lines right after it
    // skipped, and the part's lines up to the next boundary line, open or close
    while i < lines.len() {
        match boundary_line(lines[i], boundary) {
            Some(true) => break,
            Some(false) => {
                i += 1;
                while i < lines.len() && boundary_line(lines[i], boundary).is_some() {
                    i += 1;
                }
                let start = i;
                while i < lines.len() && boundary_line(lines[i], boundary).is_none() {
                    i += 1;
                }
                parts.push(&lines[start..i]);
            }
            None => i += 1,
        }
    }
    for lines in parts {
        let lines: Vec<&[u8]> = lines.to_vec();
        let mut header_lines = Vec::new();
        let mut body_at = lines.len();
        for (i, line) in lines.iter().enumerate() {
            let text = latin1(line);
            if !header_line(&text) {
                let blank = matches!(*line, b"\r\n" | b"\r" | b"\n");
                body_at = if blank { i + 1 } else { i };
                break;
            }
            header_lines.push(text);
        }
        let headers = parse_headers(&header_lines.concat());
        let get = |name: &str| {
            headers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| mime_header(&latin1_bytes(value)))
        };
        let mut payload: Vec<u8> = lines[body_at.min(lines.len())..].concat();
        for ending in [&b"\r\n"[..], b"\r", b"\n"] {
            if payload.ends_with(ending) {
                payload.truncate(payload.len() - ending.len());
                break;
            }
        }
        let disposition = get("content-disposition");
        let ctype = get("content-type");
        let of = |header: &Option<String>, name: &str| param(header.as_deref()?, name);
        let name = of(&disposition, "name");
        // `get_filename()`
        let filename = of(&disposition, "filename")
            .or_else(|| of(&ctype, "name"))
            .map(|f| strip(&unquote_param(&f)).to_owned())
            .filter(|f| !f.is_empty());
        match filename {
            Some(filename) => files.push(File {
                name,
                filename,
                content_type: content_type(ctype.as_deref()),
                data: payload,
            }),
            None => fields.push((name, String::from_utf8_lossy(&payload).into_owned())),
        }
    }
    (fields, files)
}

// -- SimpleCookie ---------------------------------------------------------------------------

const RESERVED: [&str; 10] = [
    "expires",
    "path",
    "comment",
    "domain",
    "max-age",
    "secure",
    "httponly",
    "version",
    "samesite",
    "partitioned",
];
const FLAGS: [&str; 3] = ["secure", "httponly", "partitioned"];

fn ascii_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c')
}

fn ascii_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn key_char(c: char) -> bool {
    ascii_word(c) || "!#%&'~_`><@,:/$*+-.^|)(?}{=".contains(c)
}

fn value_char(c: char) -> bool {
    key_char(c) || c == '[' || c == ']'
}

/// `(\s+|;|$)` after `\s*`, at `p`: where the match ends.
fn cookie_tail(s: &[char], p: usize) -> Option<usize> {
    let w = s[p..].iter().take_while(|&&c| ascii_space(c)).count();
    let q = p + w;
    if s.get(q) == Some(&';') {
        Some(q + 1)
    } else if q == s.len() || (q + 1 == s.len() && s[q] == '\n') || w >= 1 {
        Some(q)
    } else {
        None
    }
}

/// The ends of the values `_CookiePattern`'s `val` group can take at `p`, in the order its
/// backtracking tries them.
fn cookie_values(s: &[char], p: usize) -> Vec<usize> {
    let n = s.len();
    let at = |i: usize| s.get(i).copied();
    let mut ends = Vec::new();
    // "(?:[^\\"]|\\.)*"
    if at(p) == Some('"') {
        let mut i = p + 1;
        loop {
            match at(i) {
                Some('"') => {
                    ends.push(i + 1);
                    break;
                }
                Some('\\') if at(i + 1).is_some_and(|c| c != '\n') => i += 2,
                Some('\\') | None => break,
                Some(_) => i += 1,
            }
        }
    }
    // (\w{3,6}day|\w{3}),\s[\w\d\s-]{9,11}\s[\d:]{8}\sGMT
    let words = s[p..].iter().take_while(|&&c| ascii_word(c)).count();
    let mut heads = Vec::new();
    for k in (3..=6).rev() {
        if k <= words && s.get(p + k..p + k + 3) == Some(&['d', 'a', 'y'][..]) {
            heads.push(p + k + 3);
        }
    }
    if words >= 3 {
        heads.push(p + 3);
    }
    for head in heads {
        if at(head) != Some(',') || !at(head + 1).is_some_and(ascii_space) {
            continue;
        }
        let start = head + 2;
        let run = s[start.min(n)..]
            .iter()
            .take_while(|&&c| ascii_word(c) || ascii_space(c) || c == '-')
            .count();
        for len in (9..=11).rev().filter(|&len| len <= run) {
            let mut i = start + len;
            if !at(i).is_some_and(ascii_space) {
                continue;
            }
            i += 1;
            if !(0..8).all(|k| at(i + k).is_some_and(|c| c.is_ascii_digit() || c == ':')) {
                continue;
            }
            i += 8;
            if at(i).is_some_and(ascii_space) && s.get(i + 1..i + 4) == Some(&['G', 'M', 'T'][..]) {
                ends.push(i + 4);
            }
        }
    }
    // [LegalValueChars]*
    let run = s[p.min(n)..].iter().take_while(|&&c| value_char(c)).count();
    ends.extend((0..=run).rev().map(|len| p + len));
    ends
}

/// `_CookiePattern.match(s, i)`: the key, the value (`None` without `=`), and the match's end.
fn cookie_match(s: &[char], i: usize) -> Option<(String, Option<String>, usize)> {
    let start = i + s[i..].iter().take_while(|&&c| ascii_space(c)).count();
    let run = s[start..].iter().take_while(|&&c| key_char(c)).count();
    for k in 1..=run {
        let key_end = start + k;
        let key: String = s[start..key_end].iter().collect();
        let eq = key_end + s[key_end..].iter().take_while(|&&c| ascii_space(c)).count();
        if s.get(eq) == Some(&'=') {
            let spaces = s[eq + 1..].iter().take_while(|&&c| ascii_space(c)).count();
            for w in (0..=spaces).rev() {
                let p = eq + 1 + w;
                for end in cookie_values(s, p) {
                    if let Some(stop) = cookie_tail(s, end) {
                        return Some((key, Some(s[p..end].iter().collect()), stop));
                    }
                }
            }
        }
        if let Some(stop) = cookie_tail(s, key_end) {
            return Some((key, None, stop));
        }
    }
    None
}

/// `http.cookies._unquote`.
fn cookie_unquote(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() < 2 || chars[0] != '"' || chars[chars.len() - 1] != '"' {
        return value.to_owned();
    }
    let inner = &chars[1..chars.len() - 1];
    let mut out = String::new();
    let mut i = 0;
    while i < inner.len() {
        if inner[i] == '\\' && i + 1 < inner.len() {
            let octal = inner.get(i + 1..i + 4).filter(|d| {
                ('0'..='3').contains(&d[0]) && d[1..].iter().all(|c| ('0'..='7').contains(c))
            });
            if let Some(digits) = octal {
                let code = digits
                    .iter()
                    .fold(0, |n, c| n * 8 + c.to_digit(8).unwrap_or(0));
                out.extend(char::from_u32(code));
                i += 4;
                continue;
            }
            if inner[i + 1] != '\n' {
                out.push(inner[i + 1]);
                i += 2;
                continue;
            }
        }
        out.push(inner[i]);
        i += 1;
    }
    out
}

fn control(text: &str) -> bool {
    text.chars().any(|c| c <= '\x1f' || c == '\x7f')
}

/// `SimpleCookie(header)[name].value`, or `None` when it has no such cookie; `Err` where
/// Python raises `CookieError` (an illegal key, an unknown attribute, a control char).
pub fn cookie(header: &str, name: &str) -> Result<Option<String>, String> {
    let s: Vec<char> = header.chars().collect();
    let mut i = 0;
    let mut items: Vec<(bool, String, Option<String>)> = Vec::new();
    let mut seen = false;
    while i < s.len() {
        let Some((key, value, end)) = cookie_match(&s, i) else {
            break;
        };
        i = end;
        let lower = key.to_lowercase();
        if let Some(attribute) = key.strip_prefix('$') {
            if seen {
                items.push((true, attribute.to_owned(), value));
            }
        } else if RESERVED.contains(&lower.as_str()) {
            if !seen {
                return Ok(None);
            }
            match value {
                None if FLAGS.contains(&lower.as_str()) => {
                    items.push((true, key, Some("True".to_owned())));
                }
                None => return Ok(None),
                Some(value) => items.push((true, key, Some(cookie_unquote(&value)))),
            }
        } else if let Some(value) = value {
            items.push((false, key, Some(value)));
            seen = true;
        } else {
            return Ok(None);
        }
    }
    let error = |text: String| Err(format!("http.cookies.CookieError: {text}"));
    let mut found = None;
    for (attribute, key, value) in items {
        let value = value.unwrap_or_else(|| "None".to_owned());
        if attribute {
            let lower = key.to_lowercase();
            if !RESERVED.contains(&lower.as_str()) {
                return error(format!("Invalid attribute {}", repr(&lower)));
            }
            if control(&lower) || control(&value) {
                return error(format!(
                    "Control characters are not allowed in cookies {} {}",
                    repr(&lower),
                    repr(&value)
                ));
            }
            if lower != "comment" && value.contains(';') {
                return error(format!(
                    "Reserved character ';' is not allowed in cookie attribute value {} {}",
                    repr(&lower),
                    repr(&value)
                ));
            }
            continue;
        }
        let legal = |c: char| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~:".contains(c);
        if !key.chars().all(legal) {
            return error(format!("Illegal key {}", repr(&key)));
        }
        let real = cookie_unquote(&value);
        if control(&key) || control(&real) || control(&value) {
            return error(format!(
                "Control characters are not allowed in cookies {} {} {}",
                repr(&key),
                repr(&real),
                repr(&value)
            ));
        }
        if key == name {
            found = Some(real);
        }
    }
    Ok(found)
}

// -- answers ----------------------------------------------------------------------------------

/// `BaseHTTPRequestHandler.responses`: the reason phrase and the explanation of a code.
pub fn reason(code: u16) -> (&'static str, &'static str) {
    match code {
        200 => ("OK", "Request fulfilled, document follows"),
        302 => ("Found", "Object moved temporarily -- see URI list"),
        400 => ("Bad Request", "Bad request syntax or unsupported method"),
        403 => (
            "Forbidden",
            "Request forbidden -- authorization will not help",
        ),
        404 => ("Not Found", "Nothing matches the given URI"),
        414 => ("URI Too Long", "URI is too long"),
        431 => (
            "Request Header Fields Too Large",
            "The server is unwilling to process the request because its header fields are too \
             large",
        ),
        501 => ("Not Implemented", "Server does not support this operation"),
        505 => ("HTTP Version Not Supported", "Cannot fulfill request"),
        _ => ("", ""),
    }
}

/// An answer, as it goes on the wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub bytes: Vec<u8>,
}

/// What a handler answers: `_send`'s body, of the Python type it would be.
pub enum Body {
    /// A dict or a list: `json.dumps(body)`, `application/json`.
    Json(Value),
    Text(String),
    Bytes(Vec<u8>),
}

/// A handler's answer, before the request's version and the date make it bytes.
pub struct Answer {
    pub status: u16,
    pub body: Body,
    pub ctype: String,
    pub headers: Vec<(String, String)>,
}

impl Answer {
    /// `_send(status, body)` with `text/html`.
    pub fn new(status: u16, body: Body) -> Self {
        Answer {
            status,
            body,
            ctype: "text/html".to_owned(),
            headers: Vec::new(),
        }
    }

    pub fn ctype(mut self, ctype: &str) -> Self {
        self.ctype = ctype.to_owned();
        self
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }
}

/// The header lines of `send_response(code, message)`: the status line, `Server` and `Date`.
fn status_lines(code: u16, message: &str, date: &str) -> String {
    format!("HTTP/1.0 {code} {message}\r\nServer: {SERVER}\r\nDate: {date}\r\n")
}

/// `send_header(name, value)`: its line in latin-1 (`encode('latin-1', 'strict')`), a value with
/// line breaks as it is; `Err` with Python's `UnicodeEncodeError` for a char past latin-1.
fn header_bytes(name: &str, value: &str) -> Result<Vec<u8>, String> {
    let line = format!("{name}: {value}\r\n");
    let past = |c: char| u32::from(c) > 0xFF;
    let Some((start, first)) = line.chars().enumerate().find(|&(_, c)| past(c)) else {
        return Ok(latin1_bytes(&line));
    };
    let run = line.chars().skip(start).take_while(|&c| past(c)).count();
    let what = match (run, u32::from(first)) {
        (1, code @ ..=0xFFFF) => format!("character '\\u{code:04x}' in position {start}"),
        (1, code) => format!("character '\\U{code:08x}' in position {start}"),
        _ => format!("characters in position {start}-{}", start + run - 1),
    };
    Err(format!(
        "UnicodeEncodeError: 'latin-1' codec can't encode {what}: ordinal not in range(256)"
    ))
}

/// Why a request got no answer: Python's exception, and the answer's status when only its headers
/// failed, which `send_response` has logged by then.
pub struct Unsent {
    pub status: Option<u16>,
    pub error: String,
}

impl From<String> for Unsent {
    fn from(error: String) -> Unsent {
        Unsent {
            status: None,
            error,
        }
    }
}

/// `_send`: the answer's bytes (only the body for an HTTP/0.9 request); `Err` where
/// `json.dumps` raises, or a header is past latin-1.
pub fn send(answer: Answer, http09: bool, date: &str) -> Result<Response, Unsent> {
    let (body, ctype) = match answer.body {
        Body::Json(value) => (
            py::dumps(&value, py::DEFAULT_SEPARATORS)?.into_bytes(),
            "application/json".to_owned(),
        ),
        Body::Text(text) => (text.into_bytes(), answer.ctype),
        Body::Bytes(bytes) => (bytes, answer.ctype),
    };
    if http09 {
        return Ok(Response {
            status: answer.status,
            bytes: body,
        });
    }
    let mut head = status_lines(answer.status, reason(answer.status).0, date);
    head.push_str(&format!(
        "Content-Type: {ctype}\r\nContent-Length: {}\r\n",
        body.len()
    ));
    let mut bytes = latin1_bytes(&head);
    for (name, value) in &answer.headers {
        bytes.extend(header_bytes(name, value).map_err(|error| Unsent {
            status: Some(answer.status),
            error,
        })?);
    }
    bytes.extend(b"\r\n");
    bytes.extend(body);
    Ok(Response {
        status: answer.status,
        bytes,
    })
}

/// `http.server.DEFAULT_ERROR_MESSAGE` of Python 3.15.3.
const ERROR_PAGE: &str = "<!DOCTYPE HTML>
<html lang=\"en\">
    <head>
        <meta charset=\"utf-8\">
        <style type=\"text/css\">
            :root {
                color-scheme: light dark;
            }
        </style>
        <title>Error response</title>
    </head>
    <body>
        <h1>Error response</h1>
        <p>Error code: CODE</p>
        <p>Message: MESSAGE.</p>
        <p>Error code explanation: CODE - EXPLAIN.</p>
    </body>
</html>
";

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// `send_error(code, message, explain)`: the message that `-v` logs, and the answer (with no
/// body for a `HEAD`, and only its body for HTTP/0.9).
pub fn send_error(
    code: u16,
    message: Option<&str>,
    explain: Option<&str>,
    head: &Head,
    date: &str,
) -> (String, Response) {
    let http09 = head.http09();
    let (short, long) = reason(code);
    let message = message.unwrap_or(short).to_owned();
    let explain = explain.unwrap_or(long);
    // filled in one pass, as Python's `%`: a message holding a field's name stays as it is
    let mut page = String::with_capacity(ERROR_PAGE.len() + message.len() + explain.len());
    let mut rest = ERROR_PAGE;
    let fields = ["CODE", "MESSAGE", "EXPLAIN"];
    while let Some((at, field)) = fields
        .iter()
        .filter_map(|field| rest.find(field).map(|at| (at, *field)))
        .min()
    {
        page.push_str(&rest[..at]);
        page.push_str(&match field {
            "CODE" => code.to_string(),
            "MESSAGE" => html_escape(&message),
            _ => html_escape(explain),
        });
        rest = &rest[at + field.len()..];
    }
    page.push_str(rest);
    let mut bytes = Vec::new();
    if !http09 {
        let mut lines = status_lines(code, &message, date);
        lines.push_str("Connection: close\r\n");
        lines.push_str(&format!(
            "Content-Type: text/html;charset=utf-8\r\nContent-Length: {}\r\n\r\n",
            page.len()
        ));
        bytes = latin1_bytes(&lines);
    }
    if head.command != "HEAD" {
        bytes.extend(page.into_bytes());
    }
    (
        message,
        Response {
            status: code,
            bytes,
        },
    )
}

/// A text of latin-1 chars as its bytes (`encode('latin-1')`); others as `?`, which the
/// simulator's own lines never hold (`header_bytes` checks an answer's headers).
fn latin1_bytes(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?'))
        .collect()
}

/// The declared `Content-Length` as `int()` reads it: `Ok(None)` without one.
pub fn content_length(head: &Head) -> Result<Option<i64>, String> {
    match head.header("Content-Length").filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(text) => py::py_int(text).map(Some),
    }
}

/// `rfile.read(length)`: that many bytes, or less at the end; a negative length reads to the
/// end.
pub fn read_body(reader: &mut impl BufRead, length: i64) -> io::Result<Vec<u8>> {
    let mut body = Vec::new();
    if length < 0 {
        reader.read_to_end(&mut body)?;
    } else if length > 0 {
        reader.take(length as u64).read_to_end(&mut body)?;
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(raw: &str) -> Read0 {
        read_head(&mut raw.as_bytes()).unwrap()
    }

    #[test]
    fn request_lines_as_http_server_reads_them() {
        let Read0::Ok(h) =
            head("GET //status.cgi?x=1 HTTP/1.1\r\nHost: a\r\nX-CSRF-ID: t \r\n\r\n")
        else {
            panic!()
        };
        assert_eq!(
            (h.command.as_str(), h.path.as_str()),
            ("GET", "/status.cgi?x=1")
        );
        assert_eq!(h.header("x-csrf-id"), Some("t "));
        assert!(matches!(head(""), Read0::Nothing));
        assert!(matches!(head("\r\n"), Read0::Nothing));
        assert!(matches!(
            head("GET / HTTP/2.0\r\n\r\n"),
            Read0::Error(_, 505, _, _)
        ));
        assert!(matches!(
            head("GET / HTTP/1\r\n\r\n"),
            Read0::Error(_, 400, _, _)
        ));
        assert!(matches!(
            head("GET / x HTTP/1.1\r\n\r\n"),
            Read0::Error(_, 400, _, _)
        ));
        assert!(matches!(head("POST /\r\n"), Read0::Error(_, 400, _, _)));
        let Read0::Ok(h) = head("GET /\r\n") else {
            panic!()
        };
        assert!(h.http09());
    }

    #[test]
    fn headers_as_email_parses_them() {
        let headers = parse_headers("A: 1\r\n folded\r\nB:2\r\nbad line\r\nC: 3\r\n");
        assert_eq!(
            headers,
            [
                ("A".into(), "1\r\n folded".into()),
                ("B".into(), "2".into())
            ]
        );
    }

    #[test]
    fn query_and_path() {
        assert_eq!(
            urlsplit("/a/b?x=1&y#frag").unwrap(),
            ("/a/b".into(), "x=1&y".into())
        );
        assert_eq!(
            parse_qsl("a=1&&b=&c&d=%C3%A9+x&e=%zz%4"),
            [
                ("a".into(), "1".into()),
                ("b".into(), "".into()),
                ("c".into(), "".into()),
                ("d".into(), "é x".into()),
                ("e".into(), "%zz%4".into())
            ]
        );
        assert_eq!(unquote_plus("%C3"), "\u{fffd}");
    }

    #[test]
    fn headers_are_written_in_latin_1_or_not_at_all() {
        let error = |value: &str| header_bytes("Location", value).unwrap_err();
        let at = |what: &str| {
            format!(
                "UnicodeEncodeError: 'latin-1' codec can't encode {what}: ordinal not in range(256)"
            )
        };
        assert_eq!(
            header_bytes("Location", "/a\u{f1}o").unwrap(),
            b"Location: /a\xf1o\r\n"
        );
        assert_eq!(
            header_bytes("Location", "/\r\nX: 1").unwrap(),
            b"Location: /\r\nX: 1\r\n"
        );
        assert_eq!(error("/\u{4e2d}"), at("character '\\u4e2d' in position 11"));
        assert_eq!(
            error("\u{1f600}/"),
            at("character '\\U0001f600' in position 10")
        );
        assert_eq!(
            error("/\u{4e2d}\u{6587}x\u{4e2d}"),
            at("characters in position 11-12")
        );
    }

    #[test]
    fn cookies_as_simple_cookie_reads_them() {
        let name = "AIROS_68D79A98FBFF";
        assert_eq!(
            cookie("AIROS_68D79A98FBFF=abc; ok=1", name),
            Ok(Some("abc".into()))
        );
        assert_eq!(
            cookie("ok=1;AIROS_68D79A98FBFF=\"a\\\"b\"", name),
            Ok(Some("a\"b".into()))
        );
        assert_eq!(cookie("path=/; AIROS_68D79A98FBFF=x", name), Ok(None));
        assert_eq!(
            cookie("a=1; Path=/; AIROS_68D79A98FBFF=x", name),
            Ok(Some("x".into()))
        );
        assert!(cookie("a,b=1", name).is_err());
        assert_eq!(cookie("", name), Ok(None));
    }

    #[test]
    fn multipart_fields_and_files() {
        let body = b"--XX\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--XX\r\n\
Content-Disposition: form-data; name=\"f\"; filename=\"c.cfg\"\r\nContent-Type: \
application/octet-stream\r\n\r\nx=1\n\r\n--XX--\r\n";
        let (fields, files) = parse_body("multipart/form-data; boundary=XX", body);
        assert_eq!(fields, [(Some("a".into()), "1".into())]);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].data, b"x=1\n");
        assert_eq!(files[0].content_type, "application/octet-stream");
    }
}
