//! One request to a web, and its answer (C8; AD-14, AD-38): what goes on the wire and how the
//! answer is read are those of Python's `http.client`, on a connection of its own that ends with
//! it. Nothing else in this crate opens a connection to a web, and no redirect is followed.
//!
//! It neither words its errors for the user nor writes them in the debug log: each caller does,
//! since the Python's `AirOS` and its active search do it each in its way.

use std::fmt;
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use airos_tui_core_config::port::config::is_digits;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::repr::repr;

use crate::error::Transport;
use crate::{idna, tls};

/// `_MAXLINE`: the longest line of a head.
const MAX_LINE: usize = 65536;
/// `_MAXHEADERS` and `_MAXINTERIMRESPONSES`: the most headers, and the most `100 Continue`.
const MAX_HEADERS: usize = 100;
/// "Host is down", which `ErrorKind` does not name.
const EHOSTDOWN: i32 = 112;

/// What a request asks for. An antenna takes no other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
        }
    }
}

/// A request, as C8 has it. It may hold a password or a session, so it has no `Debug`.
pub struct Request<'a> {
    pub method: Method,
    /// A name or an address, with no brackets.
    pub host: &'a str,
    pub port: u16,
    /// Over TLS with no certificate checked, which is only for an antenna: Ubiquiti's servers need
    /// another TLS, which checks theirs (E08).
    pub tls: bool,
    /// As it is sent, with its query.
    pub path: &'a str,
    /// The port that `Host` leaves out.
    pub host_default_port: u16,
    /// Those that go after `Host`, `Accept-Encoding` and `Content-Length`.
    pub headers: &'a [(String, String)],
    pub body: Option<&'a [u8]>,
    pub connect_timeout: Duration,
    /// For each read and each write, not for the whole answer.
    pub read_timeout: Duration,
    /// The most bytes of the answer's body to read. With a limit, a body shorter than its
    /// `Content-Length` is given as it came.
    pub body_limit: Option<usize>,
    /// A connection already open, for this request alone.
    pub stream: Option<TcpStream>,
}

/// What a web answered. It may hold a session or a configuration, which its `Debug` leaves out.
#[derive(Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    /// In their order, the repeated ones too.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Answer {
    /// The first header of this name, in any case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.all(name).next()
    }

    /// Every header of this name, in any case.
    pub fn all<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a str> {
        let named = self.headers.iter();
        let named = named.filter(move |(found, _)| found.eq_ignore_ascii_case(name));
        named.map(|(_, value)| value.as_str())
    }
}

impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (headers, bytes) = (self.headers.len(), self.body.len());
        write!(
            f,
            "Answer({}, {headers} headers, {bytes} bytes)",
            self.status
        )
    }
}

/// Why a request got no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub error: Transport,
    /// What the Python's exception says, or rustls.
    pub reason: String,
    pub source: Source,
}

/// What failed, where `Failure::error` does not tell it: the Python's class of exception.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The connection, or what came through it.
    Wire,
    /// `ssl.SSLError`.
    Tls,
    /// `ValueError`: a header that cannot be sent, which is a slip of the caller.
    Caller,
}

impl Failure {
    /// Any failure that C8 does not name.
    pub fn other(reason: String, source: Source) -> Self {
        Self {
            error: Transport::Other(reason.clone()),
            reason,
            source,
        }
    }

    /// `http.client`'s exception, as its `repr()`.
    fn bad_answer(reason: String) -> Self {
        Self {
            error: Transport::BadAnswer(reason.clone()),
            reason,
            source: Source::Wire,
        }
    }

    /// `UnicodeError`, or an `InvalidURL` of the host.
    fn invalid_address(host: &str) -> Self {
        Self {
            error: Transport::InvalidAddress(host.to_owned()),
            reason: host.to_owned(),
            source: Source::Wire,
        }
    }

    /// `OSError`.
    pub fn from_io(error: &io::Error) -> Self {
        if let Some(error) = tls::rustls_error(error) {
            return tls::failed(error, false);
        }
        let reason = strerror(error);
        let error = match error.kind() {
            ErrorKind::ConnectionRefused => Transport::Refused,
            ErrorKind::TimedOut | ErrorKind::WouldBlock => Transport::Timeout,
            ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable => Transport::Unreachable,
            _ if error.raw_os_error() == Some(EHOSTDOWN) => Transport::Unreachable,
            _ => return Self::other(reason, Source::Wire),
        };
        Self {
            error,
            reason,
            source: Source::Wire,
        }
    }
}

/// The system's text of an error, without what Rust adds to it.
fn strerror(error: &io::Error) -> String {
    let text = error.to_string();
    let lookup = "failed to lookup address information: ";
    let text = text.strip_prefix(lookup).unwrap_or(&text);
    let number = error.raw_os_error().map(|n| format!(" (os error {n})"));
    let bare = number.and_then(|number| text.strip_suffix(&number));
    bare.unwrap_or(text).to_owned()
}

/// Gives a header its value: in its place if its name is there already, in any case, or after the
/// others.
pub fn set_header(headers: &mut Vec<(String, String)>, name: &str, value: &str) {
    let mut named = headers.iter_mut();
    match named.find(|(found, _)| found.eq_ignore_ascii_case(name)) {
        Some((_, old)) => value.clone_into(old),
        None => headers.push((name.to_owned(), value.to_owned())),
    }
}

/// `_validate_host`: whether a host has no space and no control character.
pub fn valid_host(host: &str) -> bool {
    !host.contains(disallowed)
}

/// `_contains_disallowed_url_pchar_re`.
fn disallowed(c: char) -> bool {
    c <= ' ' || c == '\u{7f}'
}

/// Sends the request and reads its answer. What cannot be sent is refused before it connects. The
/// connection ends with the request, also one that it was given.
pub fn request(request: Request<'_>) -> Result<Answer, Failure> {
    let invalid = || Failure::invalid_address(request.host);
    if !valid_host(request.host) {
        return Err(invalid());
    }
    let (head, name) = head(&request)?;
    let opened;
    let stream = match &request.stream {
        Some(stream) => stream,
        None => {
            opened = connect(&name, request.port, request.connect_timeout)?;
            &opened
        }
    };
    let set = stream
        .set_read_timeout(Some(request.read_timeout))
        .and_then(|()| stream.set_write_timeout(Some(request.read_timeout)));
    set.map_err(|error| Failure::from_io(&error))?;
    if request.tls {
        exchange(tls::open(stream, &name)?, &head, &request)
    } else {
        exchange(stream, &head, &request)
    }
}

/// The request's head, in bytes, and the host's name as the network takes it. Its errors are
/// `putrequest`'s and `putheader`'s.
fn head(request: &Request<'_>) -> Result<(Vec<u8>, String), Failure> {
    let invalid = || Failure::invalid_address(request.host);
    let path = if request.path.is_empty() {
        "/"
    } else {
        request.path
    };
    if let Some(found) = path.chars().find(|&c| disallowed(c)) {
        let message = format!(
            "URL can't contain control characters. {} (found at least {})",
            repr(path),
            repr(&found.to_string())
        );
        return Err(Failure::bad_answer(raised("InvalidURL", &message)));
    }
    if !path.is_ascii() {
        return Err(invalid());
    }
    let name = idna::encode(request.host).ok_or_else(invalid)?;
    // (an IPv6 address in brackets, and without its zone)
    let mut host = match name.split_once('%') {
        _ if !name.contains(':') => name.clone(),
        Some((address, _)) => format!("[{address}]"),
        None => format!("[{name}]"),
    };
    if request.port != request.host_default_port {
        host.push_str(&format!(":{}", request.port));
    }

    let mut headers = Vec::new();
    set_header(&mut headers, "Host", &host);
    set_header(&mut headers, "Accept-Encoding", "identity");
    let length = request.body.map(<[u8]>::len);
    if let Some(length) = length.or((request.method == Method::Post).then_some(0)) {
        set_header(&mut headers, "Content-Length", &length.to_string());
    }
    for (name, value) in request.headers {
        set_header(&mut headers, name, value);
    }
    let mut head = format!("{} {path} HTTP/1.1\r\n", request.method.as_str()).into_bytes();
    for (name, value) in &headers {
        let name = Some(name).filter(|name| name.is_ascii());
        let name = name.ok_or_else(invalid)?.as_bytes();
        let space = |b: &u8| b.is_ascii_whitespace() || *b == 0x0b;
        if name.first().is_none_or(space) || name.iter().any(|b| b":\r\n".contains(b)) {
            return Err(unsendable("name", name));
        }
        let value: Option<Vec<u8>> = value.chars().map(|c| u8::try_from(c).ok()).collect();
        let value = value.ok_or_else(invalid)?;
        if breaks_the_line(&value) {
            return Err(unsendable("value", &value));
        }
        head.extend_from_slice(name);
        head.extend_from_slice(b": ");
        head.extend(value);
        head.extend_from_slice(b"\r\n");
    }
    head.extend_from_slice(b"\r\n");
    Ok((head, name))
}

/// `_is_illegal_header_value`: a line end that no space follows, which would start another header.
fn breaks_the_line(value: &[u8]) -> bool {
    value.iter().enumerate().any(|(at, b)| {
        let next = value.get(at + 1);
        match b {
            b'\n' => !matches!(next, Some(b' ' | b'\t')),
            b'\r' => !matches!(next, Some(b' ' | b'\t' | b'\n')),
            _ => false,
        }
    })
}

/// A header's name or value that cannot be sent, with the Python's text.
fn unsendable(what: &str, bytes: &[u8]) -> Failure {
    let reason = format!("Invalid header {what} {}", bytes_repr(bytes));
    Failure::other(reason, Source::Caller)
}

/// `repr()` of some bytes.
fn bytes_repr(bytes: &[u8]) -> String {
    let double = bytes.contains(&b'\'') && !bytes.contains(&b'"');
    let quote = if double { '"' } else { '\'' };
    let mut out = format!("b{quote}");
    for &b in bytes {
        if b == b'"' || (b == b'\'' && double) {
            out.push(char::from(b));
        } else {
            out.extend(b.escape_ascii().map(char::from));
        }
    }
    out.push(quote);
    out
}

/// `repr()` of an exception with that message.
fn raised(class: &str, message: &str) -> String {
    format!("{class}({})", repr(message))
}

/// `socket.create_connection`: each address of the name in its turn, and the last one's error.
fn connect(name: &str, port: u16, timeout: Duration) -> Result<TcpStream, Failure> {
    let unresolved = |reason: String| Failure {
        error: Transport::Unresolved(reason.clone()),
        reason,
        source: Source::Wire,
    };
    let found = (name, port).to_socket_addrs();
    let found = found.map_err(|error| unresolved(strerror(&error)))?;
    let mut failure = unresolved("getaddrinfo returns an empty list".to_owned());
    for address in found {
        match TcpStream::connect_timeout(&address, timeout) {
            Ok(stream) => {
                // (as the Python; without it, the request is only slower)
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
            Err(error) => failure = Failure::from_io(&error),
        }
    }
    Err(failure)
}

/// Sends the head and the body, and reads the answer.
fn exchange(
    mut stream: impl Read + Write,
    head: &[u8],
    request: &Request<'_>,
) -> Result<Answer, Failure> {
    let sent = stream
        .write_all(head)
        .and_then(|()| stream.write_all(request.body.unwrap_or_default()))
        .and_then(|()| stream.flush());
    sent.map_err(|error| Failure::from_io(&error))?;
    let mut reader = BufReader::new(stream);
    let status = read_status(&mut reader)?;
    let headers = parse_headers(&read_headers(&mut reader)?);
    let mut answer = Answer {
        status,
        headers,
        body: Vec::new(),
    };
    answer.body = read_body(&mut reader, &answer, request.body_limit)?;
    Ok(answer)
}

/// `readline`, whose line keeps its end, unless the stream ends first: at the end, it is empty.
/// `what` names it if it is too long.
fn read_line(reader: &mut impl BufRead, what: &str) -> Result<Vec<u8>, Failure> {
    let mut line = Vec::new();
    let mut limited = reader.by_ref().take(MAX_LINE as u64 + 1);
    let read = limited.read_until(b'\n', &mut line);
    read.map_err(|error| Failure::from_io(&error))?;
    if line.len() > MAX_LINE {
        let message = format!("got more than {MAX_LINE} bytes when reading {what}");
        return Err(Failure::bad_answer(raised("LineTooLong", &message)));
    }
    Ok(line)
}

/// Whether a line ends a head, as the end of the stream does.
fn is_blank(line: &[u8]) -> bool {
    matches!(line, b"\r\n" | b"\n" | b"")
}

/// `decode("iso-8859-1")`.
fn latin1(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

/// `_read_status`, past the `100 Continue` that come before the answer (`begin`).
fn read_status(reader: &mut impl BufRead) -> Result<u16, Failure> {
    for _ in 0..MAX_HEADERS {
        let line = latin1(&read_line(reader, "status line")?);
        if line.is_empty() {
            let message = "Remote end closed connection without response";
            return Err(Failure::bad_answer(raised("RemoteDisconnected", message)));
        }
        let mut words = line.split(py::py_isspace).filter(|word| !word.is_empty());
        let (version, status) = (words.next().unwrap_or_default(), words.next());
        let status = status.and_then(|status| py::py_int(status).ok());
        let status = status.and_then(|status| u16::try_from(status).ok());
        let status = status.filter(|status| (100..=999).contains(status));
        let Some(status) = status.filter(|_| version.starts_with("HTTP/")) else {
            return Err(Failure::bad_answer(raised("BadStatusLine", &line)));
        };
        if status == 100 {
            read_headers(reader)?;
        } else if version == "HTTP/0.9" || version.starts_with("HTTP/1.") {
            return Ok(status);
        } else {
            return Err(Failure::bad_answer(raised("UnknownProtocol", version)));
        }
    }
    Err(too_many("interim responses"))
}

fn too_many(what: &str) -> Failure {
    let message = format!("got more than {MAX_HEADERS} {what}");
    Failure::bad_answer(raised("HTTPException", &message))
}

/// `_read_headers`: the lines of a head up to its blank one, as one text.
fn read_headers(reader: &mut impl BufRead) -> Result<String, Failure> {
    let mut text = String::new();
    for count in 0.. {
        let line = read_line(reader, "header line")?;
        if is_blank(&line) {
            break;
        }
        if count == MAX_HEADERS {
            return Err(too_many("headers"));
        }
        text.push_str(&latin1(&line));
    }
    Ok(text)
}

/// The headers of a head as the email parser gives them, which `http.client` uses: a `\r` alone
/// ends a line too; a folded line stays in its value, with its line end; the first one that is no
/// header ends them.
fn parse_headers(mut text: &str) -> Vec<(String, String)> {
    let mut headers: Vec<(String, String)> = Vec::new();
    let mut folds = false; // (whether a folded line goes on with the last header)
    while !text.is_empty() {
        let end = text.find(['\r', '\n']).map_or(text.len(), |at| {
            at + if text[at..].starts_with("\r\n") { 2 } else { 1 }
        });
        let line;
        (line, text) = text.split_at(end);
        if line.starts_with([' ', '\t']) {
            if let Some((_, value)) = headers.last_mut().filter(|_| folds) {
                value.push_str(line);
            }
            continue;
        }
        folds = false;
        if line.starts_with("From ") {
            continue; // (a mailbox's envelope)
        }
        let Some((name, value)) = line.split_once(':') else {
            break;
        };
        if !name.bytes().all(|b| b.is_ascii_graphic()) {
            break;
        }
        if !name.is_empty() {
            headers.push((name.to_owned(), value.to_owned()));
            folds = true;
        }
    }
    for (_, value) in &mut headers {
        let trimmed = value.trim_start_matches([' ', '\t', '\r', '\n']);
        *value = trimmed.trim_end_matches(['\r', '\n']).to_owned();
    }
    headers
}

/// `HTTPResponse.read`: the body, up to its last chunk, its `Content-Length` or the end of the
/// stream, or to the limit.
fn read_body(
    reader: &mut impl BufRead,
    answer: &Answer,
    limit: Option<usize>,
) -> Result<Vec<u8>, Failure> {
    let coding = answer.header("Transfer-Encoding").unwrap_or_default();
    if coding.eq_ignore_ascii_case("chunked") {
        return read_chunks(reader, limit);
    }
    let length = if matches!(answer.status, 100..200 | 204 | 304) {
        Some(0)
    } else {
        let length = answer.header("Content-Length").unwrap_or_default();
        let length = length.trim_matches([' ', '\t']);
        // (one past 64 bits never comes whole)
        is_digits(length).then(|| length.parse().unwrap_or(u64::MAX))
    };
    let limit = limit.map(|limit| limit as u64);
    let wanted = [length, limit].into_iter().flatten().min();
    let body = read_up_to(reader, wanted.unwrap_or(u64::MAX))?;
    match length.map(|length| length - body.len() as u64) {
        Some(missing @ 1..) if limit.is_none() => Err(Failure::bad_answer(format!(
            "IncompleteRead({} bytes read, {missing} more expected)",
            body.len()
        ))),
        _ => Ok(body),
    }
}

/// `_read_chunked`: a body cut in its chunks is an error, also with a limit.
fn read_chunks(reader: &mut impl BufRead, limit: Option<usize>) -> Result<Vec<u8>, Failure> {
    let mut body = Vec::new();
    let cut =
        |body: &[u8]| Failure::bad_answer(format!("IncompleteRead({} bytes read)", body.len()));
    loop {
        let line = read_line(reader, "chunk size")?;
        let Some(size) = chunk_size(&line) else {
            return Err(cut(&body));
        };
        if size == 0 {
            read_trailer(reader)?;
            return Ok(body);
        }
        let room = limit.map_or(u64::MAX, |limit| (limit - body.len()) as u64);
        let wanted = size.min(room);
        let chunk = read_up_to(reader, wanted)?;
        if (chunk.len() as u64) < wanted {
            return Err(cut(&body));
        }
        body.extend(chunk);
        if room <= size {
            return Ok(body);
        }
        // (its line end, whatever it is; if it is cut, so is the next size)
        read_up_to(reader, 2)?;
    }
}

/// `_read_next_chunk_size`: the number, without its extensions.
fn chunk_size(line: &[u8]) -> Option<u64> {
    let size = line.split(|&b| b == b';').next()?;
    let size = str::from_utf8(size).ok()?;
    let size = size.trim_end_matches([' ', '\t', '\n', '\r', '\u{b}', '\u{c}']);
    let hex = !size.is_empty() && size.bytes().all(|b| b.is_ascii_hexdigit());
    // (one past 64 bits never comes whole)
    hex.then(|| u64::from_str_radix(size, 16).unwrap_or(u64::MAX))
}

/// `_read_and_discard_trailer`.
fn read_trailer(reader: &mut impl BufRead) -> Result<(), Failure> {
    for _ in 0..=MAX_HEADERS {
        if is_blank(&read_line(reader, "trailer line")?) {
            return Ok(());
        }
    }
    Err(too_many("trailers"))
}

/// `wanted` bytes, or those that come before the stream ends.
fn read_up_to(reader: &mut impl BufRead, wanted: u64) -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    let read = reader.by_ref().take(wanted).read_to_end(&mut bytes);
    read.map_err(|error| Failure::from_io(&error))?;
    Ok(bytes)
}
