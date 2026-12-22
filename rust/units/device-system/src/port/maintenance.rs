//! What the System page's Device Maintenance needs (airOS 8: its MaintenanceView): where the device
//! is after a reset, the names of its files and the kind of a configuration backup. A backup is a
//! text here: nothing opens a file.

use airos_tui_core_config::port::config::{Config, Flavor, int, looks_like_cfg};
use airos_tui_core_config::port::py::{self, Pattern};
use serde_json::{Map, Value};

use super::text::text;

/// The web's defaultUrl: where it goes after a reset.
pub const DEFAULT_URL: &str = "http://192.168.1.20/";
/// Its defaultUserName and defaultPassword.
pub const DEFAULT_USER: &str = "ubnt";
pub const DEFAULT_PASSWORD: &str = "ubnt";
/// The seconds that it waits after a reset, plus board.reboot.
pub const RESET_WAIT: i64 = 25;

/// Between the parts of the device's backup file, a whole line: `### PART ###`, or with its marks, as
/// 8.7.x writes it when the password is SHA-512 (`### PART SHA512 ###`; its backupcfg splits on
/// `/^### PART.*###$/`).
pub static PART_RE: Pattern = Pattern::new(r"\A### PART.*###\z");
/// The passwords that airOS 8 hands over as `-` in getcfg.cgi (its web strips users.1-3.password
/// before saving): the only ones that a backup made from what airos-tui reads lacks.
static MASKED_KEY: Pattern = Pattern::new(r"\Ausers\.\d+\.password\n?\z");

/// How long the web waits after a reset before going to the default address: 25 seconds plus the
/// board's reboot time (board.reboot).
pub fn reset_wait(board: &Map<String, Value>) -> Result<i64, String> {
    let reboot = board.get("board.reboot").map_or(Ok(None), int)?;
    Ok(RESET_WAIT.saturating_add(reboot.unwrap_or(0)))
}

/// `_device_file`: the firmware's prefix and the MAC without its colons, WA-68D79A98FBFF.
fn device_file(
    full_version: &str,
    board: &Map<String, Value>,
    ext: &str,
) -> Result<String, String> {
    let prefix = full_version.split('.').next().unwrap_or_default();
    let mac = board.get("board.hwaddr").filter(|mac| py::truthy(mac));
    let mac = mac.map_or(Ok(""), |mac| text(mac, "replace"))?;
    let name = format!("{prefix}-{}.{ext}", mac.replace(':', ""));
    let plain = |c: char| c.is_ascii_alphanumeric() || "_.-".contains(c);
    Ok(name.replace(|c| !plain(c), "_"))
}

/// The name that the web gives the support file: WA-68D79A98FBFF.sup.
pub fn support_filename(full_version: &str, board: &Map<String, Value>) -> Result<String, String> {
    device_file(full_version, board, "sup")
}

/// The name that the device gives its configuration's backup (cfg.cgi): WA-68D79A98FBFF.cfg.
pub fn backup_filename(full_version: &str, board: &Map<String, Value>) -> Result<String, String> {
    device_file(full_version, board, "cfg")
}

/// The configuration (system.cfg) in a backup file: the last of its parts that is one (cfg.cgi puts
/// others before it). `None` if there is none.
pub fn backup_config_part(text: &str) -> Option<String> {
    let lines = py::splitlines(text);
    let parts = lines.split(|line| PART_RE.is_match(line));
    let mut parts = parts.map(|lines| lines.join("\n") + "\n");
    parts.rfind(|part| looks_like_cfg(part))
}

/// `web`: a backup as the device's web makes it (cfg.cgi, with the password hashes), to upload as it
/// does; `airos-tui`: one that airos-tui saved from what it reads, where airOS 8 shows the passwords
/// as `-` (uploading it would put `-` as the password); `None`: not an airOS configuration.
pub fn backup_kind(text: &str) -> Option<&'static str> {
    let cfg = Config::new(&backup_config_part(text)?, Flavor::V8);
    let mut keys = cfg.keys();
    let masked = keys.any(|key| MASKED_KEY.is_match(key) && cfg.get(key) == Some("-"));
    Some(if masked { "airos-tui" } else { "web" })
}
