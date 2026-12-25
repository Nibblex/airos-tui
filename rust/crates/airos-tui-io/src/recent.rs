//! The devices connected to lately (`airos_tui/cli.py`): `recent.json`, in the Python's format
//! (INV-5), with the address and the user of each, never a password.

use std::fs;
use std::io::{self, Write as _};

use airos_tui_core_config::port::py::{Kind, kind, py_str, py_strip, truthy};
use airos_tui_device_client::port::json;
use serde::Serialize as _;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::{Value, json};

use crate::address::{Scheme, Zone, host_port, unless};
use crate::data::DataDir;

/// `RECENT_FILE`'s name in the Data folder.
pub const RECENT_FILE: &str = "recent.json";
/// The most devices that it keeps.
pub const RECENT_MAX: usize = 10;

/// A device connected to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recent {
    /// Its address, as `device_address` writes it.
    pub target: String,
    /// Its user, or empty.
    pub user: String,
}

/// `recent_devices`: the devices connected to lately, the newest first. None if the file cannot be
/// read, is no JSON or holds no list, and without the entries that are not valid.
pub fn recent_devices(dir: &DataDir) -> Vec<Recent> {
    let Some(data) = read(dir) else {
        return Vec::new();
    };
    let Kind::List(items) = kind(&data) else {
        return Vec::new();
    };
    items.iter().filter_map(entry).take(RECENT_MAX).collect()
}

/// `json.load` of the file, or `None` where it raises an `OSError` or a `ValueError`: bytes that
/// are no UTF-8, or that start with a BOM, are among them. So is a file nested past 1,000 levels,
/// a known difference (`docs/design.md`).
fn read(dir: &DataDir) -> Option<Value> {
    let text = fs::read_to_string(dir.path().join(RECENT_FILE)).ok()?;
    json::loads(&text).ok()?
}

/// An entry of the list, if it is a dict with an address.
fn entry(item: &Value) -> Option<Recent> {
    let Kind::Dict(item) = kind(item) else {
        return None;
    };
    let target = py_strip(item.get("target")?.as_str()?);
    let user = item.get("user").filter(|user| truthy(user));
    (!target.is_empty()).then(|| Recent {
        target: target.to_owned(),
        user: user.map(py_str).unwrap_or_default(),
    })
}

/// `device_address`: how a device is written to come back to it: its host, and its port if it is
/// not its scheme's; without its protocol, so that it is found out again (and, if only its HTTP
/// answers, asked again before sending the password unencrypted).
pub fn device_address(host: &str, scheme: &str, port: u16) -> String {
    let usual = match scheme {
        "https" => Scheme::Https,
        _ => Scheme::Http,
    };
    host_port(host, Zone::Kept, unless(usual.port(), port))
}

/// `remember_device`: puts a device first among the recent ones, by its `device_address`, once. If
/// the file cannot be written, nothing is said: the address is asked as before.
pub fn remember_device(dir: &DataDir, address: &str, user: &str) {
    let first = Recent {
        target: address.to_owned(),
        user: user.to_owned(),
    };
    let others = recent_devices(dir).into_iter();
    let others = others.filter(|device| device.target != address);
    let devices: Vec<Recent> = std::iter::once(first)
        .chain(others)
        .take(RECENT_MAX)
        .collect();
    let _ = write(dir, &devices);
}

/// `forget_devices`: removes the file. With none, nothing is to be done; one that cannot be removed
/// is the system's error.
pub fn forget_devices(dir: &DataDir) -> io::Result<()> {
    match fs::remove_file(dir.path().join(RECENT_FILE)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

/// Writes the file beside the one there, which it then replaces, as
/// `json.dump(…, ensure_ascii=False, indent=1)`.
fn write(dir: &DataDir, devices: &[Recent]) -> io::Result<()> {
    let device = |d: &Recent| json!({"target": d.target, "user": d.user});
    let devices: Value = devices.iter().map(device).collect();
    let mut text = Vec::new();
    let indent = PrettyFormatter::with_indent(b" ");
    devices.serialize(&mut Serializer::with_formatter(&mut text, indent))?;
    let new = format!("{RECENT_FILE}.new");
    dir.private_file(&new)?.write_all(&text)?;
    fs::rename(dir.path().join(new), dir.path().join(RECENT_FILE))
}
