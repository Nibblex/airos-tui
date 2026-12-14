//! airOS 8's web and its API (`web8.py`): the dispatcher's order of checks and the eleven paths
//! of this story, as the Python simulator answers them. Every other path is unknown for now:
//! without a session 403, with one 404 (`/api/warnings` and `/api/fw/update-check`, which every
//! airos-tui start asks for, included: the client tolerates it, as from an airOS 8 without them).
//!
//! The dispatcher is the Python's tables (`V8_OPEN`, `V8_ANY`, `V8_POST`, `V8_ONLY_IF`), so later
//! stories add their paths as rows.

use std::fs::File;
use std::io::Read;

use airos_tui_sim_data::port::{py, regdomain_v8, tables};
use serde_json::{Value, json};

use crate::clock;
use crate::device::{Cfg, Device, cfg_text, int_of_float, is_password_key, parse_cfg};
use crate::http::{self, Answer, Body, Field, File as Upload, Head};

/// The session cookie's name: `AIROS_` and the device's MAC.
pub fn cookie_name() -> String {
    format!("AIROS_{}", tables::MAC)
}

/// A request as the handlers read it.
pub struct Request<'a> {
    pub method: &'a str,
    /// `urlsplit(path).path`.
    pub path: &'a str,
    /// `parse_qsl` of the query, in order (`self.query` is its dict: the last one wins).
    pub query: &'a [(String, String)],
    pub form: &'a [Field],
    pub files: &'a [Upload],
    pub head: &'a Head,
    /// The session cookie's value.
    pub sid: Option<&'a str>,
}

impl Request<'_> {
    /// `self.form.get(name)`.
    pub fn form(&self, name: &str) -> Option<&str> {
        http::lookup(self.form, name)
    }

    /// `self.query.get(name)`.
    pub fn query(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

type Handler = fn(&mut Device, &Request<'_>) -> Result<Answer, String>;

/// `V8_OPEN`: answered without a session.
const OPEN: &[(&str, Handler)] = &[
    ("/poll.cgi", poll_cgi),
    ("/", root),
    ("/api/info/public", api_info_public),
    ("/api/auth", api_auth),
];
/// `V8_ANY`: with a session, by any method.
const ANY: &[(&str, Handler)] = &[
    ("/status.cgi", status_cgi),
    ("/getcfg.cgi", getcfg_cgi),
    ("/test_mode.cgi", test_mode_cgi),
];
/// `V8_POST`: with a session, by POST.
const POST: &[(&str, Handler)] = &[
    ("/writecfg.cgi", writecfg_cgi),
    ("/apply.cgi", apply_cgi),
    ("/discard.cgi", discard_cgi),
    ("/reboot.cgi", reboot_cgi),
];

fn find(table: &[(&str, Handler)], path: &str) -> Option<Handler> {
    table.iter().find(|(p, _)| *p == path).map(|(_, h)| *h)
}

/// `_v8_takes`: what else a path needs (`V8_ONLY_IF`); otherwise 404.
fn takes(path: &str, req: &Request<'_>) -> bool {
    match path {
        "/api/auth" => req.method == "POST",
        "/reboot.cgi" => req.form("reboot") == Some("yes"),
        _ => true,
    }
}

/// `_v8(method, path)`: the open paths, then the session (else 403), then the rest.
pub fn handle(dev: &mut Device, req: &Request<'_>) -> Result<Answer, String> {
    if let Some(handler) = find(OPEN, req.path).filter(|_| takes(req.path, req)) {
        return handler(dev, req);
    }
    let csrf = dev.sessions.get(req.sid.unwrap_or(""));
    if csrf.is_none_or(|csrf| req.head.header("X-CSRF-ID") != Some(csrf.as_str())) {
        return Ok(Answer::new(
            403,
            Body::Json(json!({"error": "unauthorized"})),
        ));
    }
    if let Some(handler) = find(ANY, req.path) {
        return handler(dev, req);
    }
    if req.method != "POST" {
        return Ok(not_found());
    }
    match find(POST, req.path).filter(|_| takes(req.path, req)) {
        Some(handler) => handler(dev, req),
        None => Ok(not_found()),
    }
}

fn not_found() -> Answer {
    Answer::new(404, Body::Text("not found".into()))
}

fn ok_json(value: Value) -> Result<Answer, String> {
    Ok(Answer::new(200, Body::Json(value)))
}

fn poll_cgi(_: &mut Device, _: &Request<'_>) -> Result<Answer, String> {
    Ok(Answer::new(200, Body::Text(String::new())))
}

fn root(_: &mut Device, _: &Request<'_>) -> Result<Answer, String> {
    Ok(Answer::new(
        200,
        Body::Text("<html>airOS 8 (simulated)</html>".into()),
    ))
}

/// `BOARD[8]`'s pairs.
fn board() -> &'static [(&'static str, &'static str)] {
    tables::BOARD
        .iter()
        .find(|(v, _)| *v == 8)
        .map_or(&[], |(_, pairs)| pairs)
}

fn api_info_public(dev: &mut Device, req: &Request<'_>) -> Result<Answer, String> {
    let name = board()
        .iter()
        .find(|(k, _)| *k == "board.name")
        .map_or("", |(_, v)| *v);
    let lang = dev
        .running
        .get("gui.language")
        .filter(|v| !v.is_empty())
        .map_or("en_US", String::as_str);
    let mut info = json!({"ui_lang": lang, "product_name": name});
    if dev.wizard {
        let key = if dev.setup_pending {
            "default_password"
        } else {
            "setup_complete"
        };
        info[key] = json!(true);
        if dev.factory_password {
            info["default_password"] = json!(true);
        }
    }
    if dev.setup_pending || req.query("force_setup_data") == Some("true") {
        let countries: Vec<Value> = tables::COUNTRIES
            .iter()
            .map(|(cc, (name, _, _))| json!({"code": cc, "name": name}))
            .collect();
        info["setup_data"] = json!({"rd_countries": countries,
                                    "license_agreement": "(simulated terms of use)"});
        if dev.setup_pending {
            info["setup_data"]["default_password"] = json!(true);
        }
    }
    if req.query("include_langs") == Some("true") {
        let langs: Vec<Value> = tables::UI_LANGS
            .iter()
            .map(|pairs| {
                Value::Object(pairs.iter().map(|(k, v)| ((*k).into(), json!(v))).collect())
            })
            .collect();
        info["ui_langs"] = Value::Array(langs);
    }
    ok_json(info)
}

/// `secrets.token_hex(16)`: 16 bytes of `/dev/urandom`, in lowercase hex (C5, without `--seed`).
fn token() -> Result<String, String> {
    let mut bytes = [0_u8; 16];
    File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut bytes))
        .map_err(|e| format!("OSError: /dev/urandom: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn api_auth(dev: &mut Device, req: &Request<'_>) -> Result<Answer, String> {
    let setup = req.form("device_setup").is_some_and(|v| !v.is_empty());
    let setup_error = if setup && dev.wizard {
        dev.first_setup(|name| req.form(name).map(str::to_owned))
    } else {
        Some("no setup".into())
    };
    let credentials = req.form("username") == Some(dev.login_name())
        && req.form("password") == dev.password.as_deref()
        && !setup;
    if setup_error.is_none() || credentials {
        let sid = token()?;
        let csrf = token()?;
        dev.sessions.insert(sid.clone(), csrf.clone());
        let board: String = board().iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        // `_cc(radio.countrycode) or 484`: an int past i64 is truthy, and no country's
        let country = dev
            .running
            .get("radio.countrycode")
            .map_or(Value::Null, |v| json!(v));
        let (ccode, rd) = match py::py_int_of(&country) {
            Ok(cc) if cc != 0 => (json!(cc), regdomain_v8(cc)?),
            Err(e) if e == py::INT_TOO_LARGE => {
                let digits = crate::argparse::int_text(country.as_str().unwrap_or(""));
                (json!({"$int": digits}), Vec::new())
            }
            _ => (json!(484), regdomain_v8(484)?),
        };
        let body = json!({
            "fullVersion": format!("WA.ar934x.{}.48279.250811.0636", dev.fw_version),
            "readOnlyUser": false, "boardinfo": board, "ccode": ccode, "rd": rd,
        });
        return Ok(Answer::new(200, Body::Json(body))
            .header(
                "Set-Cookie",
                &format!("{}={sid}; Path=/; HttpOnly", cookie_name()),
            )
            .header("Set-Cookie", "ok=1; Path=/")
            .header("X-CSRF-ID", &csrf));
    }
    if setup && dev.wizard {
        return ok_json(json!({"error": setup_error}));
    }
    Ok(Answer::new(
        403,
        Body::Json(json!({"error": "Invalid credentials"})),
    ))
}

fn status_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Answer, String> {
    ok_json(dev.status()?)
}

fn getcfg_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Answer, String> {
    let masked: Cfg = dev
        .system
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                if is_password_key(k) {
                    "-".into()
                } else {
                    v.clone()
                },
            )
        })
        .collect();
    let modified = if dev.backup_loaded { "1" } else { "0" };
    Ok(Answer::new(200, Body::Text(cfg_text(&masked)?))
        .ctype("text/plain")
        .header("X-Cfg-Modified", modified))
}

fn test_mode_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Answer, String> {
    match dev.test_until.filter(|&until| until != 0.0) {
        Some(until) => {
            let left = int_of_float(until - clock::now())?;
            ok_json(json!({"active": 1, "countdown_started": 1, "time_left": left}))
        }
        None => ok_json(json!({"active": 0, "countdown_started": 0, "time_left": 0})),
    }
}

/// `time.time() + restart + test_secs`, a float.
fn test_deadline(dev: &Device) -> Result<f64, String> {
    let secs = match &dev.test_secs {
        crate::device::Int::Small(value) => *value as f64,
        crate::device::Int::Big(text) => text.parse::<f64>().unwrap_or(f64::INFINITY),
    };
    if secs.is_infinite() {
        return Err("OverflowError: int too large to convert to float".into());
    }
    Ok(clock::now() + dev.restart + secs)
}

fn writecfg_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Answer, String> {
    let mut new = parse_cfg(req.form("cfgData").unwrap_or(""));
    if new.get("radio.status").map(String::as_str) != Some("enabled") {
        return ok_json(json!({"code": 1, "error": "Invalid configuration"}));
    }
    // like the web: a password missing from it is kept
    for (k, v) in &dev.system {
        if is_password_key(k) && !new.contains_key(k) {
            new.insert(k.clone(), v.clone());
        }
    }
    dev.system = new.clone();
    dev.running = new.clone();
    if req.form("testmode") == Some("yes") {
        dev.test_until = Some(test_deadline(dev)?);
        dev.events.push("test-start".into());
    } else {
        dev.saved = new;
        dev.test_until = None;
        dev.events.push("saved".into());
    }
    dev.soft_restart(1.0)?;
    ok_json(json!({"ok": true, "fast_restart": true, "code": 0}))
}

fn apply_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Answer, String> {
    if dev.test_until.is_some_and(|until| until != 0.0) {
        dev.saved = dev.running.clone();
        dev.test_until = None;
        dev.events.push("test-confirmed".into());
    } else if dev.backup_loaded {
        dev.apply_backup()?;
    }
    ok_json(json!({"code": 0}))
}

fn discard_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Answer, String> {
    let testmode = req.form("testmode") == Some("yes");
    if testmode && dev.test_until.is_some_and(|until| until != 0.0) {
        dev.system = dev.saved.clone();
        dev.running = dev.saved.clone();
        dev.test_until = None;
        dev.soft_restart(1.0)?;
        dev.events.push("test-discarded".into());
    } else if !testmode && dev.backup_loaded {
        dev.system = dev.running.clone();
        dev.backup_loaded = false;
        if let Some((pending, factory)) = dev.setup_before_backup.take() {
            dev.setup_pending = pending;
            dev.factory_password = factory;
        }
        dev.events.push("backup-discarded".into());
        return ok_json(json!({"ok": true, "fast_restart": true, "code": 0}));
    }
    ok_json(json!({"code": 0}))
}

fn reboot_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Answer, String> {
    dev.reboot()?;
    ok_json(json!({"ok": true}))
}
