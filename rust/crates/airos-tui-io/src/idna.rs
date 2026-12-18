//! The name of a host as it goes on the network: Python's `host.encode("idna")` (IDNA 2003), which
//! its `getaddrinfo`, its `Host` header and its TLS use.
//!
//! A name that is not ASCII goes in punycode, with the Python's name for every Latin, Greek and
//! Cyrillic letter that stays as it is there. Any other character (a letter that IDNA changes, such
//! as `ª`, a combining mark, another script) is no valid name here: a known difference, in
//! `docs/design.md`.

/// The letters of `stays`' blocks that IDNA changes into others, but for `ß` and `ς`.
#[rustfmt::skip]
const CHANGED: [char; 26] = [
    '\u{aa}', // ª
    '\u{b5}', // µ
    '\u{ba}', // º
    '\u{133}', // ĳ
    '\u{140}', // ŀ
    '\u{149}', // ŉ
    '\u{17f}', // ſ
    '\u{1c6}', // ǆ
    '\u{1c9}', // ǉ
    '\u{1cc}', // ǌ
    '\u{1f3}', // ǳ
    '\u{374}', // ʹ
    '\u{37a}', // ͺ
    '\u{3d0}', // ϐ
    '\u{3d1}', // ϑ
    '\u{3d2}', // ϒ
    '\u{3d3}', // ϓ
    '\u{3d4}', // ϔ
    '\u{3d5}', // ϕ
    '\u{3d6}', // ϖ
    '\u{3f0}', // ϰ
    '\u{3f1}', // ϱ
    '\u{3f2}', // ϲ
    '\u{3f5}', // ϵ
    '\u{1e9a}', // ẚ
    '\u{1e9b}', // ẛ
];

/// `host` in ASCII, or `None` if it is no valid name: an empty label that is not the last one, one
/// past 63 characters, or a character of those above. Its letters are in lower case, as `hostname`
/// gives them.
pub fn encode(host: &str) -> Option<String> {
    let mut labels = Vec::new();
    let mut rest = Some(host);
    while let Some(text) = rest {
        let label;
        (label, rest) = text
            .split_once('.')
            .map_or((text, None), |(label, rest)| (label, Some(rest)));
        let last_dot = label.is_empty() && rest.is_none() && !labels.is_empty();
        let label = to_ascii(label)?;
        if label.len() > 63 || (label.is_empty() && !last_dot) {
            return None;
        }
        labels.push(label);
    }
    Some(labels.join("."))
}

/// `ToASCII` of one label, but for its length.
fn to_ascii(label: &str) -> Option<String> {
    if label.is_ascii() {
        return Some(label.to_owned());
    }
    let label = label.replace('ß', "ss").replace('ς', "σ");
    if label.is_ascii() {
        return Some(label);
    }
    if label.starts_with("xn--") || !label.chars().all(|c| c.is_ascii() || stays(c)) {
        return None;
    }
    Some(format!("xn--{}", punycode(&label)?))
}

/// Whether IDNA leaves this letter as it is: those of Latin, Greek and Cyrillic, in lower case. The
/// lower case of some of Latin's is further on, among the phonetic ones (`Ɓ`, `ɓ`) or alone (`Ⱥ`,
/// `ⱥ`).
fn stays(c: char) -> bool {
    let block = matches!(c, '\u{80}'..='\u{2af}' | '\u{2c65}' | '\u{2c66}' | '\u{370}'..='\u{52f}' | '\u{1e00}'..='\u{1eff}');
    block && c.is_alphabetic() && c.to_lowercase().eq([c]) && !CHANGED.contains(&c)
}

/// RFC 3492's encoding; `None` past its numbers, which only a label far too long reaches.
fn punycode(label: &str) -> Option<String> {
    const BASE: u32 = 36;
    const T_MIN: u32 = 1;
    const T_MAX: u32 = 26;
    let digit = |d: u32| char::from_digit(if d < 26 { d + 10 } else { d - 26 }, BASE);

    let mut out: String = label.chars().filter(char::is_ascii).collect();
    let basic = u32::try_from(out.len()).ok()?;
    if basic > 0 {
        out.push('-');
    }
    let length = u32::try_from(label.chars().count()).ok()?;
    let (mut n, mut delta, mut bias, mut done) = (128, 0_u32, 72, basic);
    while done < length {
        let next = label.chars().map(u32::from).filter(|&c| c >= n).min()?;
        delta = delta.checked_add((next - n).checked_mul(done + 1)?)?;
        n = next;
        for c in label.chars().map(u32::from) {
            if c < n {
                delta = delta.checked_add(1)?;
            }
            if c != n {
                continue;
            }
            let (mut q, mut k) = (delta, BASE);
            loop {
                let t = k.saturating_sub(bias).clamp(T_MIN, T_MAX);
                if q < t {
                    break;
                }
                out.push(digit(t + (q - t) % (BASE - t))?);
                q = (q - t) / (BASE - t);
                k += BASE;
            }
            out.push(digit(q)?);

            // (the bias for the next one)
            delta /= if done == basic { 700 } else { 2 };
            done += 1;
            delta += delta / done;
            let mut k = 0;
            while delta > (BASE - T_MIN) * T_MAX / 2 {
                delta /= BASE - T_MIN;
                k += BASE;
            }
            bias = k + (BASE - T_MIN + 1) * delta / (delta + 38);
            delta = 0;
        }
        delta += 1;
        n += 1;
    }
    Some(out)
}
