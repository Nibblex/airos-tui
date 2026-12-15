//! The control API of the tests (C3, AD-29): with `--control`, the suites read and change the
//! device's state under `/__sim/`, as they do on the attributes of the Python's `Device`.
//!
//! A GET or POST there never reaches the webs: it is answered on any listener, also while the device
//! restarts or where it no longer is, under the device's lock, and it neither ticks the test mode
//! nor leaves a line in the journal or in `-v`'s log. Without `--control` it is a path as any
//! other.
//!
//! Each field has the name and the JSON of the Python's attribute (`Field`). A request that changes
//! the state is read and checked whole before any of it is made, so a `400` leaves the device as it
//! was. The floats that JSON lacks go out and come in as Python's `json` writes them: `NaN`,
//! `Infinity` and `-Infinity`. Its errors are for the tests, not for a user: plain English.

use std::io::{BufRead, Write};
use std::net::TcpStream;
use std::sync::Arc;

use airos_tui_sim_data::port::py;
use indexmap::IndexMap;
use serde_json::{Map, Value, json};

use crate::clock;
use crate::device::{Cfg, Device, Int, Session, float_json};
use crate::discovery::serve_discovery;
use crate::http::{self, Answer, Body, Head};
use crate::passwords;
use crate::server::Shared;
use crate::tools::Speedtest;

/// What `/__sim/stop` does once it has answered: the command line ends the process.
pub type Stop = Box<dyn Fn() + Send + Sync>;

/// Why a request is refused: its status and its text.
struct Refused(u16, String);

type Done<T> = Result<T, Refused>;

/// A field, a name or an argument that it does not know, or of another type.
fn bad<T>(text: impl Into<String>) -> Done<T> {
    Err(Refused(400, text.into()))
}

/// What the device's method raised.
fn raised(error: String) -> Refused {
    Refused(500, error)
}

/// Whether the control API takes this request (a GET or a POST).
pub(crate) fn takes(head: &Head) -> bool {
    head.path.starts_with("/__sim/")
}

/// Answers a control request, under the device's lock until its answer is written.
pub(crate) fn handle(
    shared: &Arc<Shared>,
    stop: &Stop,
    head: &Head,
    reader: &mut impl BufRead,
    stream: &mut TcpStream,
) {
    let path = head.path.split('?').next().unwrap_or_default();
    let post = head.command == "POST";
    let body = if post { body(head, reader) } else { Ok(vec![]) };
    let mut dev = shared.device();
    let answer = match (post, path) {
        (false, "/__sim/state") => Ok(state(&dev)),
        (true, "/__sim/state") => body
            .and_then(|body| change(&mut dev, &body))
            .map(|()| state(&dev)),
        (true, "/__sim/call") => body
            .and_then(|body| call(shared, &mut dev, &body))
            .map(|result| json!({"result": result})),
        (true, "/__sim/stop") => Ok(json!({"ok": true})),
        _ => Err(Refused(404, format!("no {} {path}", head.command))),
    };
    let stops = post && path == "/__sim/stop";
    let (status, value) = match answer {
        Ok(value) => (200, value),
        Err(Refused(status, error)) => (status, json!({"error": error})),
    };
    let response = http::send(
        Answer::new(status, Body::Json(value)),
        head.http09(),
        &clock::http_date(clock::now()),
    );
    if let Ok(response) = response {
        let _ = stream.write_all(&response.bytes);
        let _ = stream.flush();
    }
    if stops {
        stop();
    }
}

/// The body of a POST.
fn body(head: &Head, reader: &mut impl BufRead) -> Done<Vec<u8>> {
    let length = http::content_length(head).or_else(bad)?.unwrap_or(0);
    http::read_body(reader, length).or_else(|e| bad(e.to_string()))
}

/// The body as a JSON object whose keys are among `known`.
fn parts(body: &[u8], known: &[&str]) -> Done<Map<String, Value>> {
    let body = with_bare_floats(body);
    let body = serde_json::from_slice(&body).or_else(|e| bad(format!("the body: {e}")))?;
    let Value::Object(parts) = body else {
        return bad("the body: an object is needed");
    };
    only("the body", &parts, known)?;
    Ok(parts)
}

/// The floats that Python's `json` writes bare, and JSON lacks.
const BARE: [(&str, f64); 3] = [
    ("NaN", f64::NAN),
    ("Infinity", f64::INFINITY),
    ("-Infinity", f64::NEG_INFINITY),
];
/// The key of the object that stands for one of them once its body is read.
const BARE_KEY: &str = "$num";

/// A body with each bare float, outside its texts, as an object that only a float field reads:
/// `{"$num": ["NaN"]}`, whose value is a list so that no map of texts takes it.
fn with_bare_floats(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len());
    let (mut rest, mut in_text) = (body, false);
    while let Some(&c) = rest.first() {
        let mut taken = 1;
        if in_text {
            in_text = c != b'"';
            if c == b'\\' {
                taken = rest.len().min(2); // (what it escapes ends no text)
            }
        } else if let Some((name, _)) = BARE.iter().find(|(n, _)| rest.starts_with(n.as_bytes())) {
            out.extend(json!({ BARE_KEY: [name] }).to_string().into_bytes());
            rest = &rest[name.len()..];
            continue;
        } else {
            in_text = c == b'"';
        }
        out.extend(&rest[..taken]);
        rest = &rest[taken..];
    }
    out
}

/// The bare float that an object of `with_bare_floats` stands for.
fn bare_float(value: &Value) -> Option<f64> {
    let map = value.as_object().filter(|map| map.len() == 1)?;
    let [Value::String(name)] = map.get(BARE_KEY)?.as_array()?.as_slice() else {
        return None;
    };
    BARE.iter()
        .find(|(known, _)| known == name)
        .map(|(_, x)| *x)
}

/// Refuses an object with a key that is not among `known`.
fn only(what: &str, map: &Map<String, Value>, known: &[&str]) -> Done<()> {
    match map.keys().find(|key| !known.contains(&key.as_str())) {
        Some(key) => bad(format!("{what}: unknown {key:?}")),
        None => Ok(()),
    }
}

/// A value of `T`, or the refusal of `what`.
fn typed<T: Field>(what: &str, value: &Value) -> Done<T> {
    T::write(value).map_or_else(|| bad(format!("{what}: {} is needed", T::needs())), Ok)
}

// -- the fields ------------------------------------------------------------------------------

/// The type of a field: its value in JSON, as the Python's attribute would be, and back.
trait Field: Sized {
    /// What a value of it is, for an error.
    fn needs() -> String;
    fn read(&self) -> Value;
    /// `None` for a value of another type.
    fn write(value: &Value) -> Option<Self>;
}

impl Field for String {
    fn needs() -> String {
        "a text".into()
    }
    fn read(&self) -> Value {
        json!(self)
    }
    fn write(value: &Value) -> Option<String> {
        value.as_str().map(str::to_owned)
    }
}

impl Field for bool {
    fn needs() -> String {
        "a boolean".into()
    }
    fn read(&self) -> Value {
        json!(self)
    }
    fn write(value: &Value) -> Option<bool> {
        value.as_bool()
    }
}

impl Field for i64 {
    fn needs() -> String {
        "a 64-bit integer".into()
    }
    fn read(&self) -> Value {
        json!(self)
    }
    fn write(value: &Value) -> Option<i64> {
        value.as_i64()
    }
}

impl Field for Int {
    fn needs() -> String {
        i64::needs()
    }
    fn read(&self) -> Value {
        self.json()
    }
    fn write(value: &Value) -> Option<Int> {
        value.as_i64().map(Int::Small)
    }
}

/// A float takes an integer too, as the Python's attributes do, and a bare one.
impl Field for f64 {
    fn needs() -> String {
        "a number".into()
    }
    fn read(&self) -> Value {
        float_json(*self)
    }
    fn write(value: &Value) -> Option<f64> {
        value.as_f64().or_else(|| bare_float(value))
    }
}

/// `setup_before_backup`'s tuple.
impl Field for (bool, bool) {
    fn needs() -> String {
        "a list of two booleans".into()
    }
    fn read(&self) -> Value {
        json!([self.0, self.1])
    }
    fn write(value: &Value) -> Option<(bool, bool)> {
        match value.as_array()?.as_slice() {
            [Value::Bool(a), Value::Bool(b)] => Some((*a, *b)),
            _ => None,
        }
    }
}

impl Field for Speedtest {
    fn needs() -> String {
        "an object with ticket, start, duration and direction".into()
    }
    fn read(&self) -> Value {
        json!({"ticket": self.ticket, "start": self.start.read(),
               "duration": self.duration.json(), "direction": self.direction})
    }
    fn write(value: &Value) -> Option<Speedtest> {
        let map = value.as_object().filter(|map| map.len() == 4)?;
        Some(Speedtest {
            ticket: i64::write(map.get("ticket")?)?,
            start: f64::write(map.get("start")?)?,
            duration: Int::write(map.get("duration")?)?,
            direction: String::write(map.get("direction")?)?,
        })
    }
}

/// Each web's dict: airOS 8's `{"csrf": …}`, airOS 6's `{"auth": …, "token": …}`.
impl Field for Session {
    fn needs() -> String {
        "a session (csrf, or auth and token)".into()
    }
    fn read(&self) -> Value {
        match self {
            Session::V8 { csrf } => json!({"csrf": csrf}),
            Session::V6 { auth, token } => json!({"auth": auth, "token": token}),
        }
    }
    fn write(value: &Value) -> Option<Session> {
        let map = value.as_object()?;
        let text = |key: &str| String::write(map.get(key)?);
        match map.len() {
            1 => text("csrf").map(|csrf| Session::V8 { csrf }),
            2 => Some(Session::V6 {
                auth: bool::write(map.get("auth")?)?,
                token: text("token")?,
            }),
            _ => None,
        }
    }
}

impl<T: Field> Field for Option<T> {
    fn needs() -> String {
        format!("{} or null", T::needs())
    }
    fn read(&self) -> Value {
        self.as_ref().map_or(Value::Null, T::read)
    }
    fn write(value: &Value) -> Option<Option<T>> {
        if value.is_null() {
            return Some(None);
        }
        T::write(value).map(Some)
    }
}

impl<T: Field> Field for Vec<T> {
    fn needs() -> String {
        format!("a list (each item, {})", T::needs())
    }
    fn read(&self) -> Value {
        Value::Array(self.iter().map(T::read).collect())
    }
    fn write(value: &Value) -> Option<Vec<T>> {
        value.as_array()?.iter().map(T::write).collect()
    }
}

impl<T: Field> Field for IndexMap<String, T> {
    fn needs() -> String {
        format!("an object (each value, {})", T::needs())
    }
    fn read(&self) -> Value {
        // (escaped, or the JSON writer would take some keys for the bridge's markers)
        py::escaped(self.iter().map(|(k, v)| (k.clone(), v.read())).collect())
    }
    fn write(value: &Value) -> Option<IndexMap<String, T>> {
        let map = value.as_object()?.iter();
        map.map(|(k, v)| Some((k.clone(), T::write(v)?))).collect()
    }
}

/// A change of a request, checked, to make on the device.
type Change = Box<dyn FnOnce(&mut Device) -> Result<(), String>>;

fn changing(change: impl FnOnce(&mut Device) + 'static) -> Change {
    Box::new(|dev| {
        change(dev);
        Ok(())
    })
}

/// Refuses the sessions of the other airOS version: each web reads only its own.
fn own_sessions(version: i64, value: &Value) -> Done<()> {
    let sessions: IndexMap<String, Session> = typed("sessions", value)?;
    let own = |session: &Session| matches!(session, Session::V8 { .. }) == (version == 8);
    if sessions.values().all(own) {
        return Ok(());
    }
    let keys = if version == 8 {
        "csrf"
    } else {
        "auth and token"
    };
    bad(format!("sessions: airOS {version}'s ({keys}) are needed"))
}

/// The fields that are written as they are read, by the names of `Device`'s: what reads them all,
/// and the change that gives one of them a value.
macro_rules! fields {
    ($($name:ident),* $(,)?) => {
        fn read(dev: &Device, out: &mut Map<String, Value>) {
            $(out.insert(stringify!($name).to_owned(), dev.$name.read());)*
        }

        fn set(version: i64, name: &str, value: &Value) -> Done<Change> {
            if name == "sessions" {
                own_sessions(version, value)?;
            }
            $(if name == stringify!($name) {
                let value = typed(name, value)?;
                return Ok(changing(move |dev| dev.$name = value));
            })*
            match name {
                "version" | "at" | "now" => bad(format!("{name}: it is read only")),
                // a write changes the keys it names
                "board" => {
                    let keys: Cfg = typed(name, value)?;
                    Ok(changing(move |dev| dev.board.extend(keys)))
                }
                _ => bad(format!("unknown field {name:?}")),
            }
        }
    };
}

fields!(
    user,
    password,
    pw_hash,
    restart,
    test_secs,
    ip_follow,
    follow,
    web_follow,
    dhcp_ip,
    running,
    saved,
    system,
    modified,
    sessions,
    down_until,
    wizard,
    setup_pending,
    factory_password,
    setup_before_backup,
    survey_until,
    backup_loaded,
    fw_version,
    fw_pending,
    fw_third_party,
    fw_available,
    fw_check_error,
    fw_download_seconds,
    fw_download_started,
    flash_delay,
    emerg_reason,
    provmode_until,
    pings,
    speedtest,
    speedtest_speedup,
    airview_period,
    airview_frame,
    airview_at,
    on_vlan,
    radio_caps,
    unms_state,
    kicked_until,
    test_until,
    boot,
    events,
    ui_lang,
    ppp_up_at,
    prev_running,
    running_cfg_at,
);

/// Every field of C3, and `now`.
fn state(dev: &Device) -> Value {
    let mut out = Map::new();
    out.insert("version".into(), json!(dev.version));
    out.insert("at".into(), json!([dev.at.0, dev.at.1]));
    out.insert("now".into(), json!(clock::now()));
    read(dev, &mut out);
    out.insert("board".into(), dev.board.read());
    Value::Object(out)
}

// -- POST /__sim/state -----------------------------------------------------------------------

/// The parts of a change, in the order they are made.
const PARTS: [&str; 6] = [
    "replace",
    "cfg",
    "set",
    "sessions",
    "events",
    "sim_passwords",
];

fn change(dev: &mut Device, body: &[u8]) -> Done<()> {
    let parts = parts(body, &PARTS)?;
    let mut changes: Vec<Change> = Vec::new();
    for name in PARTS {
        let Some(value) = parts.get(name) else {
            continue;
        };
        let Value::Object(part) = value else {
            return bad(format!("{name}: an object is needed"));
        };
        match name {
            "replace" => {
                for (which, value) in part {
                    let (config, cfg) = (config(which)?, typed(which, value)?);
                    changes.push(changing(move |dev| *config(dev) = cfg));
                }
            }
            "cfg" => {
                for (which, value) in part {
                    let config = config(which)?;
                    let keys: IndexMap<String, Option<String>> = typed(which, value)?;
                    changes.push(changing(move |dev| edit(config(dev), keys)));
                }
            }
            "set" => {
                for (field, value) in part {
                    changes.push(set(dev.version, field, value)?);
                }
            }
            "sessions" => {
                let (clear, gone) = clear_and::<String>(name, part, "delete")?;
                changes.push(changing(move |dev| {
                    dev.sessions.retain(|id, _| !clear && !gone.contains(id));
                }));
            }
            "events" => {
                let (clear, new) = clear_and::<String>(name, part, "append")?;
                changes.push(changing(move |dev| {
                    if clear {
                        dev.events.clear();
                    }
                    dev.events.extend(new);
                }));
            }
            _ => {
                let pairs: Cfg = typed(name, value)?;
                changes.push(Box::new(move |_| {
                    pairs
                        .iter()
                        .try_for_each(|(h, p)| passwords::remember(h, p))
                }));
            }
        }
    }
    changes
        .into_iter()
        .try_for_each(|change| change(dev))
        .map_err(raised)
}

/// One of the device's three configurations, by its name.
fn config(name: &str) -> Done<fn(&mut Device) -> &mut Cfg> {
    match name {
        "running" => Ok(|dev| &mut dev.running),
        "saved" => Ok(|dev| &mut dev.saved),
        "system" => Ok(|dev| &mut dev.system),
        _ => bad(format!("unknown configuration {name:?}")),
    }
}

/// Sets each key, or deletes it (`None`), the others in their places.
fn edit(cfg: &mut Cfg, keys: IndexMap<String, Option<String>>) {
    for (key, value) in keys {
        match value {
            Some(value) => {
                cfg.insert(key, value);
            }
            None => {
                cfg.shift_remove(&key);
            }
        }
    }
}

/// `{"clear": bool, <list>: [...]}`, either of them missing.
fn clear_and<T: Field>(what: &str, part: &Map<String, Value>, list: &str) -> Done<(bool, Vec<T>)> {
    only(what, part, &["clear", list])?;
    let clear = part.get("clear").map(|value| typed("clear", value));
    let items = part.get(list).map(|value| typed(list, value));
    Ok((
        clear.transpose()?.unwrap_or(false),
        items.transpose()?.unwrap_or_default(),
    ))
}

// -- POST /__sim/call ------------------------------------------------------------------------

/// The methods it calls.
const CALLS: [&str; 13] = [
    "tick",
    "airview_data",
    "firewall_listing",
    "portfw_listing",
    "reachable_ips",
    "discovery_reply",
    "status",
    "effective_power",
    "endpoints",
    "leases",
    "set_password",
    "backup_file",
    "serve_discovery",
];

/// Bytes, as C3 writes them.
fn hex(bytes: &[u8]) -> Value {
    let digits: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    json!({ "$hex": digits })
}

fn call(shared: &Arc<Shared>, dev: &mut Device, body: &[u8]) -> Done<Value> {
    let parts = parts(body, &["name", "args"])?;
    let Some(Value::String(name)) = parts.get("name") else {
        return bad("name: a text is needed");
    };
    let args = match parts.get("args") {
        None => &[][..],
        Some(Value::Array(args)) => args,
        Some(_) => return bad("args: a list is needed"),
    };
    match (name.as_str(), args) {
        ("tick", []) => dev.tick().map(|()| Value::Null),
        ("airview_data", []) => dev.airview_data().map(|bytes| hex(&bytes)),
        ("firewall_listing", []) => dev.firewall_listing().map(Value::String),
        ("portfw_listing", []) => dev.portfw_listing().map(Value::String),
        ("reachable_ips", []) => Ok(json!(dev.reachable_ips())),
        ("discovery_reply", []) => dev.discovery_reply().map(|bytes| hex(&bytes)),
        ("status", []) => dev.status(),
        ("effective_power", []) => dev.effective_power().map(|power| json!(power)),
        ("endpoints", []) => dev.endpoints().map(|at| json!(at)),
        ("leases", []) => Ok(dev.leases()),
        ("set_password", [Value::String(password)]) => {
            dev.set_password(password).map(|()| Value::Null)
        }
        ("backup_file", []) => dev.backup_file().map(Value::String),
        // (as `S.serve_discovery(dev, bind, port)`; the address it listens at)
        ("serve_discovery", [Value::String(bind), Value::Number(port)]) if port.is_i64() => {
            serve_discovery(shared, bind, port.as_i64().unwrap_or_default())
                .map(|at| json!([at.ip().to_string(), at.port()]))
                .map_err(|e| format!("OSError: {e}"))
        }
        (known, _) if CALLS.contains(&known) => return bad(format!("{known}: other arguments")),
        _ => return bad(format!("unknown call {name:?}")),
    }
    .map_err(raised)
}
