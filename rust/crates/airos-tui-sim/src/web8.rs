//! airOS 8's web and its API (`web8.py`): the dispatcher's order of checks and every path of the
//! Python simulator's airOS 8, answered as it answers them: login, configuration and test mode
//! (story 1.6); the maintenance (story 1.7: backups, firmware and its update check, the first
//! setup, the factory reset, the passwords, the management radio, the warnings and the support
//! file); and the live and network pages (story 1.8: the tools, airView, the site survey, the
//! station kick, the firewall, port forwarding, DHCP and PPPoE listings, the country and UISP).
//! Any other path is unknown: without a session 403, with one 404.
//!
//! The dispatcher is the Python's tables (`V8_OPEN`, `V8_ANY`, `V8_POST`, `V8_ONLY_IF`).

use std::fs::File;
use std::io::Read;
use std::net::SocketAddr;

use airos_tui_sim_data::port::{py, regdomain_v8, tables};
use serde_json::{Value, json};

use crate::clock;
use crate::device::{
    Device, Int, board, cfg_text, int_of_float, is_password_key, masked, parse_cfg,
};
use crate::http::{self, Answer, Body, Field, File as Upload, Head};
use crate::tools::Speedtest;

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
    /// The listener that took the request (`self.server.server_address`).
    pub local: SocketAddr,
}

impl Request<'_> {
    /// `self.form.get(name)`.
    pub fn form(&self, name: &str) -> Option<&str> {
        http::lookup(self.form, name)
    }

    /// `self.files.get(name) or b""`: the last file of that name.
    pub fn file(&self, name: &str) -> &[u8] {
        self.files
            .iter()
            .rev()
            .find(|file| file.name.as_deref() == Some(name))
            .map_or(&[], |file| &file.data)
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

/// What a handler leaves to the server, which holds the device's lock (`dev.lock`).
pub enum Step {
    /// The answer, written under the lock.
    Answer(Answer),
    /// `/api/fw/download` with `fw_download_seconds`: the lock released while it sleeps that
    /// long (`dev.lock.release()`, `time.sleep`), then `then` answers under it again.
    Unlocked(f64, fn(&mut Device) -> Result<Answer, String>),
}

impl From<Answer> for Step {
    fn from(answer: Answer) -> Step {
        Step::Answer(answer)
    }
}

type Handler = fn(&mut Device, &Request<'_>) -> Result<Step, String>;

/// `V8_OPEN`: answered without a session.
const OPEN: &[(&str, Handler)] = &[
    ("/poll.cgi", poll_cgi),
    ("/", root),
    ("/api/info/public", api_info_public),
    ("/api/auth", api_auth),
    ("/changelog.md", changelog_md),
];
/// `V8_ANY`: with a session, by any method.
const ANY: &[(&str, Handler)] = &[
    ("/api/warnings", api_warnings),
    ("/status.cgi", status_cgi),
    ("/airviewdata.cgi", airviewdata_cgi),
    ("/getcfg.cgi", getcfg_cgi),
    ("/cfg.cgi", cfg_cgi),
    ("/test_mode.cgi", test_mode_cgi),
    ("/api/regdomain", api_regdomain),
    ("/api/firewall/user-rules", api_firewall_user_rules),
    ("/api/firewall/port-forward", api_firewall_port_forward),
    ("/api/dhcp-server/leases", api_dhcp_server_leases),
    ("/api/pppoe/info", api_pppoe_info),
    ("/survey.json.cgi", survey_json_cgi),
    ("/ipscan.cgi", ipscan_cgi),
    ("/sptest_action.cgi", sptest_action_cgi),
    ("/support.cgi", support_cgi),
];
/// `V8_POST`: with a session, by POST.
const POST: &[(&str, Handler)] = &[
    ("/stakick.cgi", stakick_cgi),
    ("/api/unms/enable", api_unms_enable),
    ("/pingtest_action.cgi", pingtest_action_cgi),
    ("/api/traceroute", api_traceroute),
    ("/discovery.cgi", discovery_cgi),
    ("/api/warnings/dismiss", api_warnings_dismiss),
    ("/api/unms/disable", api_unms_disable),
    ("/fwupl.cgi", fwupl_cgi),
    ("/fwflash.cgi", fwflash_cgi),
    ("/api/fw/update-check", api_fw_update_check),
    ("/api/fw/download", api_fw_download),
    ("/api/fw/download-progress", api_fw_download_progress),
    ("/api/fw/download-eula", api_fw_download_eula),
    ("/cfgupl.cgi", cfgupl_cgi),
    ("/reset.cgi", reset_cgi),
    ("/pwd.cgi", pwd_cgi),
    ("/api/provmode", api_provmode),
    ("/api/pppoe/restart", api_pppoe_restart),
    ("/api/regdomain/country", api_regdomain_country),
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
        "/reset.cgi" => req.form("reset") == Some("yes"),
        "/api/provmode" => matches!(req.form("action"), Some("start" | "stop")),
        "/reboot.cgi" => req.form("reboot") == Some("yes"),
        _ => true,
    }
}

/// `_v8(method, path)`: the open paths, then the session (else 403), then the rest.
pub fn handle(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    if let Some(handler) = find(OPEN, req.path).filter(|_| takes(req.path, req)) {
        return handler(dev, req);
    }
    let csrf = dev.sessions.get(req.sid.unwrap_or(""));
    if csrf.is_none_or(|csrf| req.head.header("X-CSRF-ID") != Some(csrf.as_str())) {
        return answer(403, Body::Json(json!({"error": "unauthorized"})));
    }
    if let Some(handler) = find(ANY, req.path) {
        return handler(dev, req);
    }
    if req.method != "POST" {
        return not_found();
    }
    match find(POST, req.path).filter(|_| takes(req.path, req)) {
        Some(handler) => handler(dev, req),
        None => not_found(),
    }
}

fn answer(status: u16, body: Body) -> Result<Step, String> {
    Ok(Answer::new(status, body).into())
}

fn not_found() -> Result<Step, String> {
    answer(404, Body::Text("not found".into()))
}

fn ok_json(value: Value) -> Result<Step, String> {
    answer(200, Body::Json(value))
}

fn poll_cgi(_: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    answer(200, Body::Text(String::new()))
}

fn root(_: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    answer(200, Body::Text("<html>airOS 8 (simulated)</html>".into()))
}

fn api_info_public(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let name = board(8)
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

fn api_auth(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let setup = req.form("device_setup").is_some_and(|v| !v.is_empty());
    let setup_error = if setup && dev.wizard {
        dev.first_setup(|name| req.form(name).map(str::to_owned))?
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
        let board: String = board(8).iter().map(|(k, v)| format!("{k}={v}\n")).collect();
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
        let answer = Answer::new(200, Body::Json(body))
            .header(
                "Set-Cookie",
                &format!("{}={sid}; Path=/; HttpOnly", cookie_name()),
            )
            .header("Set-Cookie", "ok=1; Path=/")
            .header("X-CSRF-ID", &csrf);
        return Ok(answer.into());
    }
    if setup && dev.wizard {
        return ok_json(json!({"error": setup_error}));
    }
    answer(403, Body::Json(json!({"error": "Invalid credentials"})))
}

/// The release notes the update check points to.
fn changelog_md(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let offered = after_first_dot(
        dev.fw_available
            .as_deref()
            .filter(|v| !v.is_empty())
            .unwrap_or("WA.v8.7.20"),
    );
    let text = format!("# airOS {offered} (simulated)\n\n- Fixes.\n");
    Ok(Answer::new(200, Body::Text(text))
        .ctype("text/markdown")
        .into())
}

/// `text.split(".", 1)[-1]`: what follows the first dot, or the whole text.
fn after_first_dot(text: &str) -> &str {
    text.split_once('.').map_or(text, |(_, rest)| rest)
}

fn api_warnings(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    ok_json(dev.warnings_info())
}

fn status_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    ok_json(dev.status()?)
}

fn getcfg_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let modified = if dev.backup_loaded { "1" } else { "0" };
    let answer = Answer::new(200, Body::Text(cfg_text(&masked(&dev.system))?))
        .ctype("text/plain")
        .header("X-Cfg-Modified", modified);
    Ok(answer.into())
}

/// "Back Up Configuration".
fn cfg_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let disposition = format!("attachment; filename=\"WA-{}.cfg\"", tables::MAC);
    let answer = Answer::new(200, Body::Text(dev.backup_file()?))
        .ctype("text/plain; charset=utf-8")
        .header("Content-Disposition", &disposition);
    Ok(answer.into())
}

/// "Download Support Info".
fn support_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let disposition = format!(
        "attachment; filename=\"WA-{}.sup\"",
        tables::MAC.to_lowercase()
    );
    let answer = Answer::new(200, Body::Bytes(dev.support_file()?))
        .ctype("application/force-download")
        .header("Content-Disposition", &disposition);
    Ok(answer.into())
}

/// "Dismiss" of the emergency notice (its web does not read the answer).
fn api_warnings_dismiss(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    dev.emerg_reason = -1;
    dev.events.push("warnings-dismissed".into());
    ok_json(json!({"ok": true}))
}

/// "Upload Firmware".
fn fwupl_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    ok_json(dev.check_firmware(req.file("fwfile")))
}

/// Discard the uploaded firmware, or write it: at once, or (with `flash_delay`) on a timer while
/// its web still answers.
fn fwflash_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    if req.form("discard") == Some("1") {
        dev.fw_pending = None;
        dev.fw_third_party = false;
        dev.events.push("fw-discarded".into());
        return ok_json(json!({"code": 0}));
    }
    let pending = dev.fw_pending.as_deref().is_some_and(|p| !p.is_empty());
    if req.form("do_update") == Some("1") && pending {
        if dev.flash_delay != 0.0 {
            let timer = dev
                .timer
                .as_ref()
                .ok_or("RuntimeError: the simulator starts no timer")?;
            timer(dev.flash_delay, Device::flash_firmware)?;
        } else {
            dev.flash_firmware()?;
        }
        return ok_json(json!({"code": 0}));
    }
    ok_json(json!({"code": 1, "message": "No firmware to update"}))
}

/// "Check Now", answered locally (INV-3): no connection leaves the simulator. The release notes'
/// address is the listener that took the request.
fn api_fw_update_check(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let forced = if req.form("force") == Some("yes") {
        "-forced"
    } else {
        ""
    };
    dev.events.push(format!("fw-check{forced}"));
    if dev.fw_check_error {
        // (as a NanoStation 5AC without internet)
        return ok_json(json!({"status": 0, "error": "connection failed",
                              "error_details": "host or service not provided, or not known"}));
    }
    let available = dev.fw_available.as_deref().filter(|v| !v.is_empty());
    let Some(available) = available.filter(|v| after_first_dot(v) != dev.fw_version) else {
        return ok_json(json!({"update": false})); // (nothing newer than it runs)
    };
    let changelog = format!(
        "http://{}:{}/changelog.md",
        req.local.ip(),
        req.local.port()
    );
    ok_json(
        json!({"date": "20261001", "version": available, "update": true, "security": "",
                   "changelog": changelog}),
    )
}

/// The download of the offered firmware, simulated: with `fw_download_seconds`, the device's
/// lock is released while it takes that long, so `download-progress` answers meanwhile.
fn api_fw_download(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    if dev.fw_download_seconds != 0.0 {
        dev.fw_download_started = Some(clock::now());
        return Ok(Step::Unlocked(dev.fw_download_seconds, fw_download_done));
    }
    fw_downloaded(dev)
}

/// `/api/fw/download` once its time is over, under the lock again.
fn fw_download_done(dev: &mut Device) -> Result<Answer, String> {
    dev.fw_download_started = None;
    match fw_downloaded(dev)? {
        Step::Answer(answer) => Ok(answer),
        Step::Unlocked(..) => Err("RuntimeError: the download waited twice".into()),
    }
}

fn fw_downloaded(dev: &mut Device) -> Result<Step, String> {
    dev.fw_pending = dev.fw_available.clone();
    dev.fw_third_party = false;
    dev.events.push("fw-downloaded".into());
    ok_json(json!({"ok": true}))
}

fn api_fw_download_progress(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let Some(since) = dev.fw_download_started else {
        return ok_json(json!({"progress": 100}));
    };
    dev.events.push("fw-download-progress".into());
    if dev.fw_download_seconds == 0.0 {
        return Err("ZeroDivisionError: float division by zero".into());
    }
    let done = int_of_float((clock::now() - since) * 100.0 / dev.fw_download_seconds)?;
    ok_json(json!({"progress": done.min(99)}))
}

fn api_fw_download_eula(_: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    answer(
        200,
        Body::Text("<h1>License</h1><p>Simulated license.</p>".into()),
    )
}

/// "Upload Configuration" (as a NanoStation 5AC answers).
fn cfgupl_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    if !dev.upload_backup(req.file("cfgfile")) {
        return ok_json(json!({"code": 1, "message": "Invalid configuration file"}));
    }
    ok_json(json!({"ok": true, "code": 0}))
}

/// "Reset to Factory Defaults".
fn reset_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    dev.factory_reset()?;
    ok_json(json!({"ok": true}))
}

/// The "Change Password" dialog: the read-only account's (no current password asked), or the
/// administrator's (the current one checked; an empty new one taken).
fn pwd_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let change = req.form("change") == Some("yes");
    if let Some(pwd) = req.form("pwd").filter(|p| !p.is_empty())
        && change
        && req.form("ro") == Some("1")
    {
        dev.set_ro_password(pwd)?;
        return ok_json(json!({"success": true}));
    }
    if !change || req.form("ro") != Some("0") || req.form("oldPwd") != dev.password.as_deref() {
        return ok_json(json!({"success": false}));
    }
    dev.set_password(req.form("pwd").unwrap_or(""))?;
    ok_json(json!({"success": true}))
}

/// The management radio: on for 15 minutes, or off.
fn api_provmode(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    dev.management_radio(req.form("action") == Some("start"))?;
    ok_json(json!({"ok": true}))
}

fn test_mode_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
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

fn writecfg_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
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

fn apply_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    if dev.test_until.is_some_and(|until| until != 0.0) {
        dev.saved = dev.running.clone();
        dev.test_until = None;
        dev.events.push("test-confirmed".into());
    } else if dev.backup_loaded {
        dev.apply_backup()?;
    }
    ok_json(json!({"code": 0}))
}

fn discard_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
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

fn reboot_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    dev.reboot()?;
    ok_json(json!({"ok": true}))
}

// -- the live and network pages (story 1.8) ------------------------------------------------------

/// `text.strip()`: without Python's whitespace around it.
fn strip(text: &str) -> &str {
    text.trim_matches(py::py_isspace)
}

/// airView's data: empty while the management radio has it.
fn airviewdata_cgi(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let body = if dev.airview_state() == 3 {
        Vec::new()
    } else {
        dev.airview_data()?
    };
    let answer = Answer::new(200, Body::Bytes(body)).ctype("application/json; charset=utf-8");
    Ok(answer.into())
}

/// The channels of a country (`cc`), else of the one it has, else 484's.
fn api_regdomain(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let cc = [
        req.query("cc"),
        dev.running.get("radio.countrycode").map(String::as_str),
    ]
    .into_iter()
    .flatten()
    .find(|cc| !cc.is_empty())
    .unwrap_or("484");
    let data = regdomain_v8(tables::cc(&json!(cc))?)?;
    ok_json(json!({"data": data}))
}

/// Its main page's device details: the firewall's rules.
fn api_firewall_user_rules(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let answer =
        Answer::new(200, Body::Text(dev.firewall_listing()?)).ctype("text/plain; charset=utf-8");
    Ok(answer.into())
}

fn api_firewall_port_forward(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let answer =
        Answer::new(200, Body::Text(dev.portfw_listing()?)).ctype("text/plain; charset=utf-8");
    Ok(answer.into())
}

fn api_dhcp_server_leases(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    ok_json(dev.leases())
}

/// The PPPoE session, with its counters; or pppd's error.
fn api_pppoe_info(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let ppp = dev.pppoe_state()?;
    if ppp.get("error").is_some() {
        return ok_json(ppp);
    }
    let mut session = ppp;
    for (key, value) in [
        ("in_bytes", 10677),
        ("in_packets", 173),
        ("out_bytes", 15628),
        ("out_packets", 115),
    ] {
        session[key] = json!(value);
    }
    ok_json(json!({"interfaces": [session]}))
}

/// The site survey: the scan takes a moment, and the web asks again (`update=last`).
fn survey_json_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    if req.query("update") != Some("last") || dev.survey_until.is_none() {
        dev.survey_until = Some(clock::now() + tables::SURVEY_TIME);
    }
    let done = dev.survey_until.is_some_and(|until| clock::now() >= until);
    let aps = &tables::SURVEY_APS;
    let found = if done { &aps[..] } else { &aps[..1] };
    let status = if done { "completed" } else { "scanning" };
    ok_json(json!({"scan_status": status, "scan_data": found}))
}

/// The destinations the network tools offer.
fn ipscan_cgi(_: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    let answer =
        Answer::new(200, Body::Text("192.168.1.1\n192.168.1.21\n".into())).ctype("text/plain");
    Ok(answer.into())
}

/// Tools → Speed Test (its web's fallback). The event comes first, whatever the request; a
/// ticket that `isdigit` takes and `int()` does not (`²`) raises: no answer.
fn sptest_action_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let action = req.query("action");
    let ticket = req.query("ticket").unwrap_or("");
    dev.events
        .push(format!("sptest:{}", action.unwrap_or("None")));
    let ticket = if crate::tools::py_isdigit(ticket) {
        match Int::parse(ticket)? {
            Int::Small(ticket) if ticket <= 999 => Some(ticket),
            _ => None,
        }
    } else {
        None
    };
    let Some(ticket) = ticket else {
        // (as a real one: HTTP 400)
        return answer(
            400,
            Body::Json(json!({"error": "Invalid \"ticket\" parameter"})),
        );
    };
    match action {
        Some("remote") => {
            if req.query("target") != Some(tables::SPEEDTEST_PEER)
                || req.query("port") != Some("80")
            {
                return ok_json(
                    json!({"status": 1, "message": "Unable to connect to remote device"}),
                );
            }
            if req.query("login") != Some(dev.user.as_str())
                || req.query("passwd") != dev.password.as_deref()
            {
                return ok_json(json!({"status": 1, "message": "Invalid credentials"}));
            }
            ok_json(json!({"status": 0, "message": "Success."}))
        }
        Some("start") => {
            let start = clock::now();
            let duration = match req.query("duration").filter(|d| !d.is_empty()) {
                Some(text) => Int::parse(text)?,
                None => Int::Small(30),
            };
            let direction = req.query("direction").filter(|d| !d.is_empty());
            dev.speedtest = Some(Speedtest {
                ticket,
                start,
                duration,
                direction: direction.unwrap_or("dx").to_owned(),
            });
            ok_json(json!({"status": 0, "message": "Success."}))
        }
        Some("status") => ok_json(dev.speedtest_status(ticket)?),
        Some("stop") => {
            dev.speedtest = None;
            ok_json(json!({"status": 0}))
        }
        _ => ok_json(json!({"status": 1, "message": "Unknown action"})),
    }
}

/// "Kick" and "Kick All" of the stations: each comes back 3 s later.
fn stakick_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let mac = req.form("staid").unwrap_or("").to_uppercase();
    if req.form("staif") != Some("ath0") || mac.is_empty() {
        return ok_json(json!({"ok": false, "error": "Invalid request"}));
    }
    for sta in dev.v8_stations()? {
        let station = sta["mac"].as_str().unwrap_or("");
        if mac == station || mac == "FF:FF:FF:FF:FF:FF" {
            dev.kicked_until
                .insert(station.to_owned(), clock::now() + 3.0);
        }
    }
    dev.events.push(format!("kick:{mac}"));
    ok_json(json!({"ok": true}))
}

/// The UISP switch of the web's header: a simulated controller is reached at uisp.example.com,
/// any other never.
fn api_unms_enable(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let key = req.form("unms_key").unwrap_or("");
    if key.is_empty() {
        return ok_json(json!({"ok": false, "error": "Invalid key"}));
    }
    for c in [&mut dev.saved, &mut dev.system, &mut dev.running] {
        c.insert("unms.status".into(), "enabled".into());
        c.insert("unms.uri".into(), key.into());
    }
    dev.unms_state = if key.contains("//uisp.example.com") {
        2
    } else {
        1
    };
    dev.events.push("unms-enabled".into());
    ok_json(json!({"ok": true}))
}

fn api_unms_disable(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    for c in [&mut dev.saved, &mut dev.system, &mut dev.running] {
        c.insert("unms.status".into(), "disabled".into());
    }
    dev.unms_state = 0;
    dev.events.push("unms-disabled".into());
    ok_json(json!({"ok": true}))
}

/// Tools → Ping: one ping each.
fn pingtest_action_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let ip = strip(req.form("ip_addr").unwrap_or(""));
    dev.events.push(format!("ping:{ip}"));
    let answer = Answer::new(200, Body::Text(dev.ping_answer(ip))).ctype("text/plain");
    Ok(answer.into())
}

/// Tools → Traceroute: one hop each (`hop` an int, else no answer).
fn api_traceroute(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let target = strip(req.form("target").unwrap_or(""));
    dev.events.push(format!("trace:{target}"));
    let hop = match req.form("hop").filter(|h| !h.is_empty()) {
        Some(text) => Int::parse(text)?,
        None => Int::Small(1),
    };
    ok_json(dev.trace_hop(target, &hop, req.form("resolve") == Some("yes")))
}

/// Tools → Discovery: what the antenna finds.
fn discovery_cgi(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let duration = req.form("duration").unwrap_or("None");
    dev.events.push(format!("discovery:{duration}"));
    if req.form("discover") != Some("y") {
        return ok_json(json!({"devices": []}));
    }
    ok_json(json!({"devices": dev.discovered()?}))
}

fn api_pppoe_restart(dev: &mut Device, _: &Request<'_>) -> Result<Step, String> {
    dev.pppoe_restart();
    ok_json(json!({"ok": true}))
}

/// The country: one of `COUNTRIES` (as `_cc` reads the form's), saved and applied.
fn api_regdomain_country(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    let ccode = req.form("ccode").map_or(Value::Null, |cc| json!(cc));
    let cc = tables::cc(&ccode)?;
    if tables::country(cc).is_none() {
        return ok_json(json!({"error": "Invalid country code"}));
    }
    dev.change_country(cc)?;
    ok_json(json!({"ok": true}))
}
