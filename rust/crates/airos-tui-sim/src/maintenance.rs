//! airOS 8's maintenance, more of `device.py`'s `Device`: the backups, the firmware, the support
//! file, the passwords, the management radio, the warnings, the first setup and the factory reset.

use std::sync::LazyLock;

use airos_tui_sim_data::port::{py, tables};
use md5::{Digest, Md5};
use regex::Regex;
use regex::bytes::Regex as BytesRegex;
use serde_json::{Value, json};

use crate::clock;
use crate::config::{Cfg, cfg_text, get, get_or, keep_passwords, masked, parse_cfg};
use crate::device::{Device, board};
use crate::passwords;
use crate::pyint::int_of_float;
use crate::pytext::{compiled, hex, py_lines};
use crate::support;

/// `BACKUP_PART_RE` (`data.py`, `^### PART.*###$` with `re.M`): lines end at `\n` only, and
/// `.` takes any other char, `\r` included.
static BACKUP_PART_RE: LazyLock<Option<Regex>> = LazyLock::new(|| compiled(r"(?m)^### PART.*###$"));

/// `setup_backup_problem`'s `#+\s*([^.]+\.v[^.]+\..*)` for `re.match`, with Python's `\s`
/// (`str.isspace`, U+001C to U+001F included).
static FIRMWARE_LINE_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| compiled(r"\A#+[\s\x1c-\x1f]*([^.]+\.v[^.]+\..*)"));

/// `check_firmware`'s `rb"\b([A-Z0-9]+)\.(v\d+\.\d+\.\d+[0-9A-Za-z.-]*)"`, a bytes pattern: ASCII
/// `\b` and `\d`.
static FIRMWARE_NAME_RE: LazyLock<Option<BytesRegex>> =
    LazyLock::new(|| BytesRegex::new(r"(?-u)\b([A-Z0-9]+)\.(v\d+\.\d+\.\d+[0-9A-Za-z.-]*)").ok());

/// `BACKUP_PART_RE.split(text)[-1]`: what follows the last match, or the whole text.
fn last_backup_part(text: &str) -> &str {
    let last = BACKUP_PART_RE
        .as_ref()
        .and_then(|re| re.find_iter(text).last());
    last.map_or(text, |m| &text[m.end()..])
}

/// `FIRMWARE_LINE_RE.match(line)`'s group, for a line of `splitlines()` (no `\n` in it).
fn firmware_line(line: &str) -> Option<&str> {
    let caps = FIRMWARE_LINE_RE.as_ref()?.captures(line)?;
    caps.get(1).map(|group| group.as_str())
}

/// `FIRMWARE_NAME_RE.search(head)`'s two groups.
fn firmware_name(head: &[u8]) -> Option<(&[u8], &[u8])> {
    let caps = FIRMWARE_NAME_RE.as_ref()?.captures(head)?;
    Some((caps.get(1)?.as_bytes(), caps.get(2)?.as_bytes()))
}

/// `_cc(text)` of a form's text: `int()`, or 0 where it raises; `None` for an int past `i64`,
/// which is no country.
fn cc_of(text: &str) -> Option<i64> {
    match py::py_int(text) {
        Ok(cc) => Some(cc),
        Err(e) if e == py::INT_TOO_LARGE => None,
        Err(_) => Some(0),
    }
}

/// `cc in COUNTRIES`.
fn is_country(cc: Option<i64>) -> bool {
    cc.is_some_and(|cc| tables::COUNTRIES.iter().any(|(code, _)| *code == cc))
}

impl Device {
    /// `apply_backup()`: a backup waiting is used and saved.
    pub fn apply_backup(&mut self) -> Result<(), String> {
        self.running = self.system.clone();
        self.saved = self.system.clone();
        self.backup_loaded = false;
        self.setup_before_backup = None;
        self.user = get_or(&self.running, "users.1.name", &self.user).to_owned();
        if get(&self.running, "users.1.password") != Some(self.pw_hash.as_str()) {
            self.pw_hash = get(&self.running, "users.1.password")
                .unwrap_or("")
                .to_owned();
            self.password = passwords::password_of(&self.pw_hash);
        }
        self.soft_restart(1.0)?;
        self.events.push("backup-applied".into());
        Ok(())
    }

    /// `factory_reset()`: the configuration it starts with (bridge, access point, user and password
    /// ubnt) and a reboot; the address stays.
    pub fn factory_reset(&mut self) -> Result<(), String> {
        let extra = if self.version == 8 {
            tables::V8_EXTRA
        } else {
            tables::V6_EXTRA
        };
        let mut c = parse_cfg(&format!(
            "{}{}{extra}",
            tables::COMMON_CFG,
            tables::NET_BRIDGE
        ));
        self.user = "ubnt".into();
        self.password = Some("ubnt".into());
        self.pw_hash = passwords::sim_hash("ubnt")?;
        c.insert("users.1.name".into(), "ubnt".into());
        c.insert("users.1.password".into(), self.pw_hash.clone());
        if c.contains_key("mac-telnetd.users.1.password") {
            c.insert("mac-telnetd.users.1.password".into(), self.pw_hash.clone());
        }
        self.saved = c.clone();
        self.system = c.clone();
        self.running = c;
        self.test_until = None;
        self.modified = false;
        self.backup_loaded = false;
        self.sessions.clear();
        self.setup_pending = self.wizard;
        self.factory_password = false;
        self.setup_before_backup = None;
        self.boot = clock::now();
        self.soft_restart(2.0)?;
        self.events.push("reset".into());
        Ok(())
    }

    /// `backup_file()`: `cfg.cgi`'s backup, as its backupcfg makes it.
    pub fn backup_file(&self) -> Result<String, String> {
        let mut head = vec![
            format!("# {}", int_of_float(clock::now())?),
            format!("#WA.{}", self.fw_version),
        ];
        // (`BOARD[8]`, whatever its version: only airOS 8's web asks for it)
        let other = (self.version != 8).then(|| board(8));
        let board = other.as_ref().unwrap_or(&self.board);
        head.extend(board.iter().map(|(k, v)| format!("{k}={v}")));
        let digest = Md5::digest(format!("{}\n", head.join("\n")).as_bytes());
        head.push(hex(&digest));
        let sha512 = get(&self.system, "users.1.password").is_some_and(|p| p.starts_with("$6$"));
        let mut out = "### PART ###\n".to_owned();
        for line in &head {
            out.push_str(&format!("#{line}\n"));
        }
        let kind = if sha512 { "SHA512 " } else { "" };
        out.push_str(&format!("### PART {kind}###\n"));
        out.push_str(&cfg_text(&self.system)?);
        Ok(out)
    }

    /// `backup_config(text)`: the configuration of a backup, its last part.
    pub fn backup_config(text: &str) -> Cfg {
        parse_cfg(last_backup_part(text))
    }

    /// `setup_backup_problem(text)`: the first setup's check of a backup, `None` or its error.
    pub fn setup_backup_problem(text: &str) -> Option<&'static str> {
        let new = Self::backup_config(text);
        let structure = ["radio.status", "radio.1.status"]
            .iter()
            .all(|k| matches!(get(&new, k), Some("enabled" | "disabled")));
        if !structure {
            return Some("Invalid configuration file structure");
        }
        let Some(fw) = py_lines(text).find_map(firmware_line) else {
            return Some("Error reading firmware version from uploaded config.");
        };
        let kind = fw.split('.').next().unwrap_or(fw);
        if kind != "WA" && kind != "XC" {
            return Some(
                "Uploaded configuration file is not compatible with current firmware version",
            );
        }
        None
    }

    /// `upload_backup(data)`: the file's last part waits to be applied; a password missing from it
    /// is kept. `false` without `radio.status=enabled`.
    pub fn upload_backup(&mut self, data: &[u8]) -> bool {
        let mut new = Self::backup_config(&String::from_utf8_lossy(data));
        if get(&new, "radio.status") != Some("enabled") {
            return false;
        }
        keep_passwords(&mut new, &self.system);
        self.system = new;
        self.backup_loaded = true;
        self.events.push("backup-uploaded".into());
        true
    }

    /// `check_firmware(data)`: `/fwupl.cgi`'s answer.
    pub fn check_firmware(&mut self, data: &[u8]) -> Value {
        let head = &data[..data.len().min(512)];
        let name = firmware_name(head);
        let Some((arch, version)) = name.filter(|_| data.starts_with(b"UBNT")) else {
            return json!({"code": 1, "err": 101, "message": "Invalid firmware file"});
        };
        if arch != b"WA" {
            return json!({"code": 1, "err": 68, "message": "Wrong firmware architecture"});
        }
        let pending = format!("WA.{}", String::from_utf8_lossy(version));
        self.fw_pending = Some(pending.clone());
        self.fw_third_party = head.windows(11).any(|w| w == b"third-party");
        self.events.push("fw-uploaded".into());
        json!({"code": 0, "version": pending, "thirdParty": self.fw_third_party})
    }

    /// `flash_firmware()`: it writes the pending firmware and reboots with it. Without one, the
    /// Python's exception.
    pub fn flash_firmware(&mut self) -> Result<(), String> {
        let pending = self
            .fw_pending
            .as_deref()
            .ok_or("AttributeError: 'NoneType' object has no attribute 'split'")?;
        let (_, version) = pending
            .split_once('.')
            .ok_or("IndexError: list index out of range")?;
        self.fw_version = version.to_owned();
        self.fw_pending = None;
        self.fw_third_party = false;
        self.system = self.saved.clone();
        self.running = self.saved.clone();
        self.test_until = None;
        self.backup_loaded = false;
        self.sessions.clear();
        self.boot = clock::now();
        self.soft_restart(3.0)?;
        self.events.push("fw-flashed".into());
        Ok(())
    }

    /// `warnings_info()`: `GET /api/warnings`.
    pub fn warnings_info(&self) -> Value {
        let pending = self.fw_pending.as_deref().unwrap_or("");
        json!({"isDefaultPasswd": self.password.as_deref() == Some("ubnt"),
               "customScripts": false, "isWatchdogReset": 0, "label": 0, "chAvailable": false,
               "emergReasonCode": self.emerg_reason,
               "firmware": {"isThirdParty": self.fw_third_party, "requirePasswd": false,
                            "version": pending, "uploaded": !pending.is_empty()}})
    }

    /// `support_file()`: `/support.cgi`'s `.tar.gz`, its folder `support-WA-<mac>` with the uptime,
    /// `status.cgi` and the configuration in use (passwords masked).
    pub fn support_file(&self) -> Result<Vec<u8>, String> {
        let folder = format!("support-WA-{}", tables::MAC.to_lowercase());
        let uptime = format!("{}\n", int_of_float(clock::now() - self.boot)?);
        let status = py::dumps_indented(&self.status()?, 1)?;
        let system = cfg_text(&masked(&self.running))?;
        support::tar_gz(
            &folder,
            &[
                ("uptime", uptime),
                ("status.cgi.txt", status),
                ("system.cfg", system),
            ],
        )
    }

    /// `set_ro_password(password)`: `/pwd.cgi` with `ro=1`, saved at once, the account on.
    pub fn set_ro_password(&mut self, password: &str) -> Result<(), String> {
        let digest = passwords::sim_hash(password)?;
        for c in self.configs() {
            c.insert("users.2.password".into(), digest.clone());
            c.insert("users.2.status".into(), "enabled".into());
        }
        self.events.push("ro-password".into());
        Ok(())
    }

    /// `management_radio(start)`: `POST /api/provmode`, on for 15 minutes or off; its web server
    /// restarts.
    pub fn management_radio(&mut self, start: bool) -> Result<(), String> {
        self.provmode_until = start.then(|| clock::now() + 900.0);
        self.soft_restart(0.5)?;
        let event = if start {
            "provmode-start"
        } else {
            "provmode-stop"
        };
        self.events.push(event.into());
        Ok(())
    }

    /// `set_password(password)`: `/pwd.cgi`, the administrator's new password, saved at once.
    pub fn set_password(&mut self, password: &str) -> Result<(), String> {
        self.password = Some(password.to_owned());
        self.pw_hash = passwords::sim_hash(password)?;
        let hash = self.pw_hash.clone();
        for c in self.configs() {
            c.insert("users.1.password".into(), hash.clone());
            if c.contains_key("mac-telnetd.users.1.password") {
                c.insert("mac-telnetd.users.1.password".into(), hash.clone());
            }
        }
        self.events.push("password".into());
        Ok(())
    }

    /// `first_setup(form)`: airOS 8's `POST /api/auth` with `device_setup`, its checks in the
    /// Python's order. The country and language (`first`) and a new administrator, then its quick
    /// restart; or a backup (`new_config`) that waits to be applied. `None`, or the error it
    /// answers. A field missing from the form is `None`, which equals a `None` password (an unknown
    /// backup's).
    pub fn first_setup(
        &mut self,
        form: impl Fn(&str) -> Option<String>,
    ) -> Result<Option<String>, String> {
        let error = |text: &str| Ok(Some(text.to_owned()));
        let kind = form("device_setup");
        let (first, cfg) = (
            kind.as_deref() == Some("first"),
            kind.as_deref() == Some("cfg"),
        );
        let backup = form("new_config").filter(|b| !b.is_empty());
        let ccode = form("new_ccode").filter(|cc| !cc.is_empty());
        if first && ccode.is_none() {
            return error("Missing device setup params.");
        }
        if first && !self.setup_pending {
            return error("Device setup is already complete.");
        }
        if !first && !(self.setup_pending || self.factory_password) {
            return error(if cfg {
                "Cannot upload backup config because device is already setup."
            } else {
                "Cannot create new username & password because they are already setup."
            });
        }
        if form("username").as_deref() != Some(self.login_name())
            || form("password") != self.password
        {
            return error("Invalid credentials");
        }
        if cfg && backup.is_none() {
            return error("Please provide backup config for device setup.");
        }
        let cc = ccode.as_deref().and_then(cc_of);
        if first && !is_country(cc) {
            return error("Invalid country code");
        }
        let cc = cc.unwrap_or(0);
        let lang = form("new_lang")
            .filter(|l| !l.is_empty())
            .unwrap_or_else(|| "en_US".into());
        if let Some(backup) = backup.filter(|_| first || cfg) {
            if let Some(problem) = Self::setup_backup_problem(&backup) {
                return error(problem);
            }
            let mut new = Self::backup_config(&backup);
            if first {
                new.insert("radio.countrycode".into(), cc.to_string());
                new.insert("radio.1.countrycode".into(), cc.to_string());
                new.insert("gui.language".into(), lang);
            }
            self.setup_before_backup = Some((self.setup_pending, self.factory_password));
            self.system = new;
            self.backup_loaded = true;
            self.setup_pending = false;
            self.factory_password = false;
            self.events.push("first-setup-backup".into());
            return Ok(None);
        }
        let user = form("new_username").filter(|u| !u.is_empty());
        let password = form("new_password").filter(|p| !p.is_empty());
        let (Some(user), Some(password)) = (user, password) else {
            return error("Please provide username and password for user setup.");
        };
        if first {
            self.change_country(cc)?;
        }
        self.pw_hash = passwords::sim_hash(&password)?;
        self.user = user.clone();
        self.password = Some(password);
        let hash = self.pw_hash.clone();
        for c in self.configs() {
            c.insert("users.1.name".into(), user.clone());
            c.insert("users.1.password".into(), hash.clone());
            if c.contains_key("mac-telnetd.users.1.password") {
                c.insert("mac-telnetd.users.1.password".into(), hash.clone());
            }
            if first {
                c.insert("gui.language".into(), lang.clone());
            }
        }
        self.setup_pending = false;
        self.factory_password = false;
        self.soft_restart(0.5)?;
        self.events.push("first-setup".into());
        Ok(None)
    }

    /// `change_country(cc)`: both country keys (and the mode of a dual-band board in `auto`),
    /// saved, and `rc.softrestart save`.
    pub fn change_country(&mut self, cc: i64) -> Result<(), String> {
        let mut c = self.system.clone();
        c.insert("radio.countrycode".into(), cc.to_string());
        c.insert("radio.1.countrycode".into(), cc.to_string());
        let modes = py::py_int(get_or(&self.board, "radio.1.ieee_modes", "0"))?;
        if modes & 5 != 0 && modes & 10 != 0 && get_or(&c, "radio.1.ieee_mode", "auto") == "auto" {
            let mode = if tables::channels(cc).len() >= 3 {
                "11acvht80"
            } else {
                "11nght40"
            };
            c.insert("radio.1.ieee_mode".into(), mode.into());
        }
        self.system = c.clone();
        self.running = c.clone();
        self.saved = c;
        self.test_until = None;
        self.soft_restart(1.0)?;
        self.events.push("country".into());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pattern_compiles() {
        assert!(BACKUP_PART_RE.is_some());
        assert!(FIRMWARE_LINE_RE.is_some());
        assert!(FIRMWARE_NAME_RE.is_some());
    }
}
