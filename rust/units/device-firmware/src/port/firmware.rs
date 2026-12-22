//! The firmware update of the web's System page (`airos_tui/device/firmware.py`; airOS 8: FwView and
//! AutoUpdateController): the version that it shows, its checks of an uploaded firmware, the messages
//! that it gives and what the device asks when it looks for updates.
//!
//! It opens nothing. The check for updates made from this computer and the downloads
//! (`check_update_here`, `download_firmware` and what they use) stay in Python until E08, with the
//! constants that only they and the firmware's screens read.
//!
//! A message that the Python writes in pieces, one a line, is a `concat!` of the same pieces: whole,
//! gate's `literals` would take it for a recorded value.

use airos_tui_core_config::port::config::{Config, int};
use airos_tui_core_config::port::py::{self, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use md5::{Digest, Md5};
use serde_json::{Map, Value, json};

/// The build number, the date and the time that a full version ends with.
static BUILD_RE: Pattern = Pattern::new(r"[.]([0-9]+)[.][0-9]{6}[.][0-9]{4}");

/// `_FW_RE`: what `isCompatibleFw` reads of a version. The Python's is `re.ASCII`: its `\d` and `\w`
/// are written out.
static FW_RE: Pattern = Pattern::new(concat!(
    r"\A(?:[A-Za-z0-9_]+\.)v([0-9]+).([0-9]+)(?:\.([0-9]{1,4})[\.|-])?",
    r"(?:[\.|-]?([a-zA-Z]+)([0-9]+)?)?",
));

/// `_WEB_FW_RE`, whose `v` is of any case.
static WEB_FW_RE: Pattern =
    Pattern::new(r"\A\w+\.(?:[^.]+\.)?([vV].*?)(?:\.[^.]+\.[^.]+\.[^.]+)?\n?\z");

/// The stages of a version before its release, in order; any other one goes after them.
const STAGES: [&str; 5] = ["devel", "test", "alpha", "beta", "rc"];

/// What `isCompatibleFw` compares of a version: its three numbers, its stage and the stage's number.
type Parts = (i64, i64, i64, usize, i64);

/// The versions before the 30 and 60 MHz channel widths, from and to.
const OLD: [(Parts, Parts); 3] = [
    ((7, 0, 0, 0, 0), (7, 1, 6, 0, 0)),
    ((7, 2, 0, 0, 0), (7, 2, 0, 3, 4)),
    ((8, 0, 0, 0, 0), (8, 0, 0, 3, 5)),
];

/// The error codes of a corrupted file.
const CORRUPTED: [i64; 10] = [99, 100, 102, 103, 104, 106, 107, 108, 110, 113];

/// The firmware series (WA, XC, XW…): the start of the version that the login hands over.
pub fn fw_prefix(full_version: &str) -> &str {
    full_version.split('.').next().unwrap_or_default()
}

/// The build number that the web shows (47873 in WA.ar934x.v8.7.14.47873.241003.1314).
pub fn fw_build(full_version: &str) -> Option<&str> {
    let found = BUILD_RE.captures(full_version)?;
    found.get(1).map(|build| build.as_str())
}

/// The version that the web compares an uploaded firmware with: WA.v8.7.14.
pub fn fw_version(full_version: &str, fwversion: &str) -> String {
    format!("{}.{fwversion}", fw_prefix(full_version))
}

/// "Check for Updates": on when it is missing, as its web shows it.
pub fn update_check_on(cfg: &Config) -> bool {
    cfg.get("update.check.status")
        .is_none_or(|value| value == "enabled")
}

/// The oldest firmware that the board takes (`board.required_fw_version`): v8.2.0.
pub fn fw_required(board: &Map<String, Value>) -> Result<String, String> {
    let n = board.get("board.required_fw_version");
    let n = n.map_or(Ok(None), int)?.unwrap_or(0);
    let byte = |shift: u32| (n >> shift) & 255;
    Ok(format!("v{}.{}.{}", byte(16), byte(8), byte(0)))
}

/// `_fw_parts`; `None` for a version that the web cannot read. A number past 64 bits is its nearest
/// end, which is on the same side of every range of `OLD`.
fn fw_parts(version: &str) -> Result<Option<Parts>, String> {
    let Some(found) = FW_RE.captures(version) else {
        return Ok(None);
    };
    let text = |group: usize| found.get(group).map(|part| part.as_str());
    let number = |group: usize| text(group).map_or(Ok(0), py::py_int);
    let stage = text(4).unwrap_or_default().to_ascii_lowercase();
    let stage = STAGES.iter().position(|name| *name == stage);
    let (major, minor, patch) = (number(1)?, number(2)?, number(3)?);
    let stage = stage.unwrap_or(STAGES.len());
    Ok(Some((major, minor, patch, stage, number(5)?)))
}

/// The web's `isCompatibleFw`: both on the same side of the 30 and 60 MHz support, or a version that
/// it cannot read.
pub fn fw_compatible(current: &str, uploaded: &str) -> Result<bool, String> {
    let (Some(a), Some(b)) = (fw_parts(current)?, fw_parts(uploaded)?) else {
        return Ok(true);
    };
    let old = |v: Parts| OLD.iter().any(|&(low, high)| low <= v && v <= high);
    Ok(old(a) == old(b))
}

/// The web's notice of an uploaded firmware, with its warnings.
pub fn fw_uploaded_text(
    version: &str,
    third_party: bool,
    current: &str,
    chanbw: Option<i64>,
) -> Result<String, String> {
    let uploaded = [("version", Arg::Str(version))];
    let mut text = tr("Uploaded Firmware Version: {version}", &uploaded);
    let warning = if third_party {
        Some(tr(
            concat!(
                "WARNING: Third-party firmware detected! Ensure you are familiar with ",
                "recovery procedure."
            ),
            &[],
        ))
    } else if let Some(width @ (30 | 60)) = chanbw {
        let width = [("width", Arg::Num(width.to_string()))];
        (!fw_compatible(current, version)?).then(|| {
            tr(
                concat!(
                    "WARNING: {width} MHz channel width is incompatible with uploaded ",
                    "firmware. Access to device may be lost."
                ),
                &width,
            )
        })
    } else {
        (current == version).then(|| {
            tr(
                "WARNING: Device already has the same firmware version.",
                &[],
            )
        })
    };
    if let Some(warning) = warning {
        text.push('\n');
        text.push_str(&warning);
    }
    Ok(text)
}

/// What the web says when the device rejects an uploaded firmware, by its error code.
pub fn fw_error(err: &Value, prefix: &str, board: &Map<String, Value>) -> Result<String, String> {
    Ok(match int(err)? {
        Some(45) => tr(
            "Incompatible firmware file uploaded. Please upload correct file and try again.",
            &[],
        ),
        Some(68) => tr(
            concat!(
                "Invalid firmware file. Please check that you have selected the correct ",
                "firmware architecture ({series}) for your device."
            ),
            &[("series", Arg::Str(prefix))],
        ),
        Some(101 | 112) => tr(
            "Invalid firmware file uploaded. Please upload correct file and try again.",
            &[],
        ),
        Some(114) => tr(
            concat!(
                "Invalid or corrupted firmware file uploaded. Please upload correct file and ",
                "try again."
            ),
            &[],
        ),
        Some(98) => tr(
            "Incorrect firmware version. Please upload {version} or newer and try again.",
            &[("version", Arg::Str(&fw_required(board)?))],
        ),
        Some(code) if CORRUPTED.contains(&code) => {
            let text = tr(
                concat!(
                    "Corrupted firmware file uploaded. Please upload correct file and try ",
                    "again."
                ),
                &[],
            );
            format!("{text} ({code})")
        }
        _ => {
            let text = tr("Firmware image check failed. Error code", &[]);
            let code = if err.is_null() {
                "?".to_owned()
            } else {
                py::py_str(err)
            };
            format!("{text}: {code}")
        }
    })
}

/// The web's version: v8.7.25 (WA) from WA.ar934x.v8.7.25.48568.260730.1010; `None` for an empty one.
pub fn fmt_version(version: &str) -> Option<String> {
    if version.is_empty() {
        return None;
    }
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() <= 3 {
        return Some(version.to_owned());
    }
    let start = parts.iter().position(|part| part.starts_with('v'));
    let start = start.unwrap_or(0);
    let short = parts[start..(start + 1).max(parts.len() - 3)].join(".");
    let prefix = parts[0];
    Some(if prefix.is_empty() || prefix.starts_with('v') {
        short
    } else {
        format!("{short} ({prefix})")
    })
}

/// The web's `getFirmwareVersion`: v8.7.25 from WA.ar934x.v8.7.25.48568.260730.1010, or nothing.
pub fn web_fw_version(text: &str) -> &str {
    let found = WEB_FW_RE.captures(text).and_then(|found| found.get(1));
    found.map_or("", |version| version.as_str())
}

/// What the device sends when it checks for updates (its `update_check`): its board's sysid, its
/// firmware's full version, the md5 of its MAC (`board.hwaddr`) and its web's language.
pub fn update_query(
    board: &Map<String, Value>,
    full_version: &str,
    cfg: &Config,
) -> Result<Value, String> {
    let at = |key: &str| board.get(key).filter(|value| py::truthy(value));
    let mac = match at("board.hwaddr") {
        None => "",
        Some(Value::String(mac)) => mac,
        Some(other) => {
            let kind = py::py_type(other);
            return Err(format!(
                "AttributeError: '{kind}' object has no attribute 'encode'"
            ));
        }
    };
    let digest = Md5::digest(mac.as_bytes());
    let hash: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    let lang = cfg.get("gui.language").filter(|lang| !lang.is_empty());
    Ok(json!({
        "sysid": at("board.sysid").cloned().unwrap_or_else(|| "".into()),
        "fwver": full_version,
        "hash": hash,
        "lang": lang.unwrap_or("en_US"),
    }))
}

/// Whether the update server's answer offers a newer firmware (`"update": "true"`, as it writes it).
pub fn has_update(info: &Map<String, Value>) -> bool {
    let update = info.get("update").map(py::py_str).unwrap_or_default();
    ["true", "1", "yes"].contains(&py::py_strip(&update).to_lowercase().as_str())
}
