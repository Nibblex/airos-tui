//! What a `multipart/form-data` body holds, as the Python simulator reads it (E01-REQ-53, 53.1):
//! the boundary, and each part's name, file name, type and content, against `email`'s own parser
//! in `python3 -I`, for the cases that the grammar of MIME parameters has and for random ones.
//!
//! Two things are known to differ and are in no case: RFC 2231's `name*=` and encoded words.

mod common;

use std::num::NonZero;
use std::thread::{available_parallelism, scope};

use airos_tui_sim::http::{File, parse_body};
use airos_tui_sim::journal::Journal;
use airos_tui_sim::server::Make;
use common::*;
use serde_json::{Value, json};

/// This suite's port, on addresses that the crate's other suites use with theirs.
const MULTIPART_PORT: i64 = PORT + 11;
/// The random cases.
const CASES: usize = 2000;

/// A request to compare: its `Content-Type` after `multipart/form-data`, a text to cut its body
/// at, and the headers of each of its parts.
struct Case {
    ctype: Vec<u8>,
    cut: Vec<u8>,
    parts: Vec<Vec<u8>>,
}

/// For each case, two bodies, cut at the boundary that Python reads (`null`, without one) and at
/// the case's own text, and what it reads in each: the fields, and the files.
const READS: &str = r#"
import email.parser, email.policy, io, json, types
from airos_simulator.server import Handler
PAYLOADS = (b"1", b"", b"x=1\n", b"a\r\n--b\r\n--\r\n", b"\xc3\xb1 \xf1", b"\r\n")
def message(ctype, raw):
    return email.parser.BytesParser(policy=email.policy.default).parsebytes(
        b"Content-Type: " + ctype.encode() + b"\r\n\r\n" + raw)
def read(ctype, raw):
    fields, files = [], []
    for part in message(ctype, raw).iter_parts():
        name = part.get_param("name", header="content-disposition")
        payload = part.get_payload(decode=True) or b""
        if part.get_filename():
            files.append([name, part.get_filename(), part.get_content_type(), payload.hex()])
        else:
            fields.append([name, payload.decode("utf-8", "replace")])
    # the simulator's own reading has the same names and contents
    own = types.SimpleNamespace(rfile=io.BytesIO(raw), headers={
        "Content-Length": str(len(raw)), "Content-Type": ctype})
    form, uploads = Handler._parse_body(own)
    assert form == dict(fields), (form, fields)
    assert {k: v.hex() for k, v in uploads.items()} == {f[0]: f[3] for f in files}
    return [fields, files]
for line in sys.stdin:
    ctype, cut, parts = (json.loads(line))
    ctype = bytes.fromhex(ctype).decode("latin-1")       # (as http.client reads a header)
    boundary = message(ctype, b"").get_boundary()
    out = []
    for text in ((boundary or "").encode(), bytes.fromhex(cut)):
        raw = b"preamble\r\n"
        for n, headers in enumerate(parts):
            raw += b"--" + text + b"\r\n" + bytes.fromhex(headers) + b"\r\n"
            raw += PAYLOADS[(n + len(ctype)) % len(PAYLOADS)] + b"\r\n"
        raw += b"--" + text + b"--\r\n"
        out.append([raw.hex(), read(ctype, raw)])
    print(json.dumps([boundary, out]))
"#;

/// What `parse_body` reads, as the script above writes it.
fn read(ctype: &[u8], raw: &[u8]) -> Value {
    let ctype: String = ctype.iter().map(|&b| char::from(b)).collect();
    let (fields, files) = parse_body(&ctype, raw);
    let file = |f: &File| json!([f.name, f.filename, f.content_type, hex(&f.data)]);
    json!([fields, files.iter().map(file).collect::<Vec<_>>()])
}

fn unhex(text: &str) -> R<Vec<u8>> {
    let digits: Option<Vec<u32>> = text.chars().map(|c| c.to_digit(16)).collect();
    let digits = digits.ok_or("no hex")?;
    Ok(digits
        .chunks(2)
        .map(|pair| pair.iter().fold(0, |n, d| n * 16 + d) as u8)
        .collect())
}

/// Compares every case with Python: the boundary that Python reads in each.
fn compare(cases: &[Case]) -> R<Vec<Option<String>>> {
    let full = |case: &Case| [b"multipart/form-data", &case.ctype[..]].concat();
    let input: Vec<String> = cases
        .iter()
        .map(|case| {
            let parts: Vec<String> = case.parts.iter().map(|part| hex(part)).collect();
            format!("{}\n", json!([hex(&full(case)), hex(&case.cut), parts]))
        })
        .collect();
    // (the time is all Python's: a process for each core)
    let cores = available_parallelism().map_or(1, NonZero::get);
    let output = scope(|scope| -> R<String> {
        let started: Vec<_> = input
            .chunks(input.len().div_ceil(cores))
            .map(|some| scope.spawn(|| python(READS, &some.concat())))
            .collect();
        let ended = started.into_iter().map(|one| one.join());
        ended
            .map(|read| read.map_err(|_| "a thread panicked")?)
            .collect()
    })?;
    assert_eq!(output.lines().count(), cases.len());
    let mut boundaries = Vec::new();
    let mut wrong = Vec::new();
    for (case, line) in cases.iter().zip(output.lines()) {
        let line: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        for body in line[1].as_array().ok_or("no bodies")? {
            let raw = unhex(body[0].as_str().ok_or("no body")?)?;
            let ours = read(&full(case), &raw);
            if ours != body[1] {
                wrong.push(format!(
                    "{:?}\n  body   {:?}\n  Python {}\n  Rust   {ours}",
                    String::from_utf8_lossy(&full(case)),
                    String::from_utf8_lossy(&raw),
                    body[1],
                ));
            }
        }
        boundaries.push(line[0].as_str().map(str::to_owned));
    }
    let (count, first) = (wrong.len(), wrong.iter().take(5));
    let first: Vec<&str> = first.map(String::as_str).collect();
    assert_eq!(count, 0, "bodies read another way:\n{}", first.join("\n"));
    Ok(boundaries)
}

/// The headers of a field and of a file.
fn two_parts() -> Vec<Vec<u8>> {
    vec![
        b"Content-Disposition: form-data; name=\"n\"\r\n".to_vec(),
        b"Content-Disposition: form-data; name=\"f\"; filename=\"c.cfg\"\r\n\
          Content-Type: application/octet-stream\r\n"
            .to_vec(),
    ]
}

#[test]
fn every_boundary_is_the_one_that_python_reads() -> R<()> {
    // what follows `boundary=`, and what is read of it
    let texts: [(&str, Option<&str>); 36] = [
        ("a(b)c", Some("a")),
        ("a(b(c)d)e", Some("a")),
        ("a(b", Some("a")),
        ("(c)XX", Some("XX")),
        ("a:b", Some("a")),
        ("a=b", Some("a")),
        ("a/b", Some("a")),
        ("a?b", Some("a")),
        ("a@b", Some("a")),
        ("a,b", Some("a")),
        ("a[b", Some("a")),
        ("a<b", Some("a")),
        ("a'b", None),
        ("a'b'c", Some("c")),
        ("'XX'", None),
        ("a%b", Some("a%b")),
        ("a*b", Some("a")),
        ("a b", Some("a")),
        ("a\"b", Some("a")),
        ("a\\b", Some("a")),
        ("\"a:b\"", Some("a:b")),
        ("\"a\\\"b\"", Some("a\"b")),
        ("\"\"", Some("")),
        ("", None),
        ("<XX>", None),
        ("\"<XX>\"", Some("XX")),
        ("\"XX", Some("XX")),
        ("\"XX; x=1", Some("XX; x=1")),
        ("\"X Y", Some("X Y")),
        ("\"XX  ", Some("XX")),
        ("\"XX\" junk", Some("XX")),
        ("XX junk; a=1", Some("XX")),
        ("XX; boundary=YY", Some("XX")),
        // (the bytes of a header are latin-1 for `http.server`, which then writes them in UTF-8)
        ("ñ", Some("Ã±")),
        // (a backslash at the end hides its quote from `get_param`, which goes on to the next)
        ("\"a\\\\\"", Some("a\\")),
        ("\"a\\\\\"; x=1", Some("a\"; x=\"1")),
    ];
    // what follows `multipart/form-data`
    let types: [(&str, Option<&str>); 17] = [
        ("", None),
        (";", None),
        ("; BOUNDARY=XX", Some("XX")),
        (" boundary=XX", None),
        ("; charset=utf-8; boundary=XX", Some("XX")),
        ("; boundary", Some("")),
        ("; boundary;", Some("")),
        ("; boundary (c)", Some("")),
        ("; boundary; boundary=XX", Some("")),
        ("; boundary=; boundary=XX", Some("XX")),
        ("; boundary x=1; boundary=XX", Some("XX")),
        ("; =XX", None),
        ("; (c) boundary (d(e)) = (f) XX", Some("XX")),
        ("; boundary=\r\n XX", Some("XX")),
        (" (a; boundary=YY); boundary=XX", Some("YY)")),
        (" (a/b); boundary=XX", Some("XX")),
        (" \"a;b\\\"\" ; boundary=XX", Some("XX")),
    ];
    let mut cases = Vec::new();
    let mut expected = Vec::new();
    for (text, read) in texts {
        cases.push(Case {
            ctype: format!("; boundary={text}").into_bytes(),
            cut: text.as_bytes().to_vec(),
            parts: two_parts(),
        });
        expected.push(read.map(str::to_owned));
    }
    for (ctype, read) in types {
        cases.push(Case {
            ctype: ctype.as_bytes().to_vec(),
            cut: b"XX".to_vec(),
            parts: two_parts(),
        });
        expected.push(read.map(str::to_owned));
    }
    // (a byte that is white space for `str.rstrip()`, and goes before the lines are compared)
    cases.push(Case {
        ctype: b"; boundary=XX\xa0".to_vec(),
        cut: b"XX\xa0".to_vec(),
        parts: two_parts(),
    });
    expected.push(Some("XX".to_owned()));
    assert_eq!(compare(&cases)?, expected);
    Ok(())
}

#[test]
fn the_boundaries_of_the_requirement_cut_where_python_cuts() {
    for (text, cut, parts) in [
        ("a(b)c", "a", 2),
        ("a(b)c", "a(b)c", 0),
        ("a:b", "a", 2),
        ("a:b", "a:b", 0),
        ("\"XX", "XX", 2),
        ("\"XX", "\"XX", 0),
    ] {
        let mut raw = Vec::new();
        for headers in two_parts() {
            raw.extend([format!("--{cut}\r\n").as_bytes(), &headers, b"\r\n1\r\n"].concat());
        }
        raw.extend(format!("--{cut}--\r\n").into_bytes());
        let (fields, files) = parse_body(&format!("multipart/form-data; boundary={text}"), &raw);
        assert_eq!(fields.len() + files.len(), parts, "{text} cut at {cut}");
    }
}

/// A case with the boundary `XX` and one part with these headers.
fn of_part(headers: &[u8]) -> Case {
    Case {
        ctype: b"; boundary=XX".to_vec(),
        cut: b"XX".to_vec(),
        parts: vec![headers.to_vec()],
    }
}

#[test]
fn every_name_and_file_name_is_the_one_that_python_reads() -> R<()> {
    const VALUES: [&[u8]; 24] = [
        b"c.cfg",
        b"\"c.cfg\"",
        "ñ".as_bytes(),
        "\"copia-ñ.cfg\"".as_bytes(),
        b"\xf1",
        b"\"a\xf1b\"",
        b"a:b",
        b"\"a:b\"",
        b"c d.cfg",
        b"\"c d.cfg\"",
        b"\"c.cfg",
        b"\"a\\\\b\"",
        b"\"a\\\\\"",
        b"\"C:\\dir\\c.cfg\"",
        b"\"a;b\"",
        b"\"\"",
        b"",
        b"\" \"",
        b"\" c.cfg \"",
        b"\"\\\"c\\\"\"",
        b"\"<c>\"",
        b"<c>",
        b"a'b'c",
        b"(c) d (e)",
    ];
    let mut cases = Vec::new();
    for value in VALUES {
        for (before, after) in [
            (&b"Content-Disposition: form-data; name="[..], &b""[..]),
            (b"Content-Disposition: form-data; name=n; filename=", b""),
            (b"Content-Disposition: form-data; filename=", b"; name=n"),
            (b"content-disposition:form-data;FileName=", b" ; NAME=n"),
            (
                b"Content-Disposition: form-data; name=n\r\nContent-Type: text/plain; name=",
                b"",
            ),
        ] {
            cases.push(of_part(&[before, value, after, b"\r\n"].concat()));
        }
    }
    for headers in [
        // bare names, and no names
        &b"Content-Disposition: form-data; name\r\n"[..],
        b"Content-Disposition: form-data; name; filename=x\r\n",
        b"Content-Disposition: form-data; name=; filename=x\r\n",
        b"Content-Disposition: form-data; name=n; filename\r\n",
        b"Content-Disposition: form-data; name=n; filename\r\nContent-Type: a/b; name=x\r\n",
        b"Content-Disposition: form-data; name; name=n\r\n",
        b"Content-Disposition: name=n; filename=x\r\n",
        b"Content-Disposition: \r\n",
        b"Content-Disposition: form-data;\r\n name=n;\r\n\tfilename=x\r\n",
        b"Content-Type: Text/Plain (a) ; name=x\r\n",
        b"X: 1\r\n",
        b"",
    ] {
        cases.push(of_part(headers));
    }
    compare(&cases)?;
    Ok(())
}

/// A text of MIME parameters, right ones and wrong ones, the first with one of `names`.
fn parameters(rng: &mut Rng, names: &[&[u8]]) -> Vec<u8> {
    const VALUES: [&[u8]; 20] = [
        b"XX",
        b"a",
        b"\"XX\"",
        b"\"a b\"",
        b"\"a;b\"",
        b"\"a\\\"b\"",
        b"\"a\\\\\"",
        b"\"\"",
        b"\"XX",
        b"\"<XX>\"",
        b"\"\\\"a\\\"\"",
        b"<XX>",
        b"a'b'c",
        b"'a'",
        "ñ".as_bytes(),
        "\"c-ñ.cfg\"".as_bytes(),
        b"\xf1",
        b"\"\xc3\"",
        b"c.cfg",
        b"",
    ];
    const NOISE: [&[u8]; 31] = [
        b" ", b"  ", b"\t", b"\r\n ", b"(c)", b"(c;d=e)", b"(a(b)", b"(a\\)", b")", b"\"", b"\\",
        b"'", b"%", b"*b", b"<", b">", b"[", b"]", b"/", b"?", b"@", b":", b",", b".", b"=", b";",
        b"x", b"\x0b", b"\x1c", b"\x85", b"\xa0",
    ];
    let mut out = Vec::new();
    for n in 0..1 + rng.next(4) {
        // (noise in one place of three)
        let noise = |rng: &mut Rng, out: &mut Vec<u8>| {
            if rng.next(3) == 0 {
                out.extend(NOISE[rng.next(NOISE.len())]);
            }
        };
        noise(rng, &mut out);
        if rng.next(12) != 0 {
            out.push(b';');
        }
        noise(rng, &mut out);
        let others: [&[u8]; 3] = [b"x", b"charset", b""];
        let first = n == 0 || rng.next(2) == 0;
        let among = if first { names } else { &others };
        out.extend(among[rng.next(among.len())]);
        noise(rng, &mut out);
        if rng.next(6) == 0 {
            continue; // (a bare name)
        }
        out.push(b'=');
        noise(rng, &mut out);
        out.extend(VALUES[rng.next(VALUES.len())]);
        noise(rng, &mut out);
    }
    out
}

#[test]
fn random_bodies_are_read_as_python_reads_them() -> R<()> {
    let mut rng = Rng(0x53);
    // (an encoded word is the one thing that the noise above could make, with its `=` and `?`)
    let mut parameters = |names: &[&[u8]]| loop {
        let text = parameters(&mut rng, names);
        if !text.windows(2).any(|pair| pair == b"=?") {
            break text;
        }
    };
    let cases: Vec<Case> = (0..CASES)
        .map(|n| {
            let header =
                |name: &str, parameters: Vec<u8>| [name.as_bytes(), &parameters, b"\r\n"].concat();
            let names: [&[u8]; 4] = [b"name", b"filename", b"Name", b"FILENAME"];
            let disposition = header("Content-Disposition: form-data", parameters(&names));
            let ctype = header("Content-Type: text/x", parameters(&[b"name", b"NAME"]));
            Case {
                // (one of four, with a boundary that is surely read, for its parts' sake)
                ctype: match n % 4 {
                    0 => b"; boundary=XX".to_vec(),
                    _ => parameters(&[b"boundary", b"BOUNDARY"]),
                },
                cut: b"XX".to_vec(),
                parts: vec![disposition.clone(), [disposition, ctype].concat()],
            }
        })
        .collect();
    let boundaries = compare(&cases)?;
    let count = |of: &dyn Fn(&Option<String>) -> bool| boundaries.iter().filter(|b| of(b)).count();
    let (none, bare) = (
        count(&Option::is_none),
        count(&|b| b.as_deref() == Some("")),
    );
    let seen = format!("{none} with no boundary and {bare} with an empty one, of {CASES}");
    assert!(none > CASES / 20 && bare > CASES / 20, "{seen}");
    assert!(none + bare < CASES / 2, "{seen}");
    Ok(())
}

#[test]
fn a_backup_with_its_name_in_utf_8_is_journaled_with_it() -> R<()> {
    let dir = scratch("multipart")?;
    let path = dir.join("journal.jsonl");
    let (shared, at) = start(Make {
        port: MULTIPART_PORT,
        journal: Some(Journal::create(&path).map_err(|e| e.to_string())?),
        ..make("127.0.0.160")
    })?;
    let at = at.to_string();
    let session = login(&at)?;
    let body = [
        "--a\r\nContent-Disposition: form-data; name=\"ñ\"\r\n\r\nsí\r\n".as_bytes(),
        b"--a\r\nContent-Disposition: form-data; name=\"\xf1\"\r\n\r\n1\r\n",
        "--a\r\nContent-Disposition: form-data; name=\"cfgfile\"; filename=\"copia-ñ.cfg\"\r\n"
            .as_bytes(),
        b"Content-Type: application/octet-stream\r\n\r\nradio.status=enabled\n\r\n--a--\r\n",
    ]
    .concat();
    let ctype = "multipart/form-data; boundary=a:b";
    let reply = send(&at, "POST", "/cfgupl.cgi", &body, ctype, Some(&session))?;
    assert_eq!(reply.status, 200);
    assert_eq!(shared.device().events, ["backup-uploaded"]);
    let lines = read_lines(&path)?;
    let line = lines.last().ok_or("no line")?;
    assert_eq!(line["form"], json!([["ñ", "sí"], ["\u{fffd}", "1"]]));
    let file = &line["files"][0];
    assert_eq!(
        [
            &file["name"],
            &file["filename"],
            &file["content_type"],
            &file["size"]
        ],
        [
            &json!("cfgfile"),
            &json!("copia-ñ.cfg"),
            &json!("application/octet-stream"),
            &json!(21)
        ]
    );
    assert_eq!(line["files"].as_array().map(Vec::len), Some(1));
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())
}
