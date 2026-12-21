//! What the program remembers of its user's choices (C20; AD-55): `settings.json`, in the Data
//! folder, written as `recent.json` is. Today it holds the colors. The Python version neither reads
//! nor deletes it (INV-5).

use std::fs;
use std::io::{self, Write as _};

use serde::Serialize as _;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::{Map, Value};

use crate::data::DataDir;

/// Its name in the Data folder.
pub const SETTINGS_FILE: &str = "settings.json";

/// The name of the colors in it.
const COLORS: &str = "colors";

/// The two sets of colors (DESIGN.md, Colors).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Colors {
    /// The sober one, which the program starts with.
    #[default]
    Dark,
    /// The one for the sun.
    Light,
}

impl Colors {
    /// The other set: what `c` changes to.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    /// Its value in the file.
    fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// The colors that the file names: dark with no file, with one that cannot be read or is no JSON
/// object, and with any other value, with no message (E03-REQ-81).
pub fn colors(dir: &DataDir) -> Colors {
    let light = read(dir)
        .and_then(|settings| settings.get(COLORS).cloned())
        .is_some_and(|value| value == Colors::Light.name());
    if light { Colors::Light } else { Colors::Dark }
}

/// The file's object, if it holds one.
fn read(dir: &DataDir) -> Option<Map<String, Value>> {
    let text = fs::read_to_string(dir.path().join(SETTINGS_FILE)).ok()?;
    match serde_json::from_str(&text).ok()? {
        Value::Object(settings) => Some(settings),
        _ => None,
    }
}

/// Writes `colors` in the file, keeping in their order the names that it does not know
/// (E03-REQ-80, E03-REQ-82): beside the one there, which it then replaces, as
/// `json.dump(…, ensure_ascii=False, indent=1)`, only for its user (INV-4). Who changes the colors
/// says nothing when it fails: they change for this run (E03-REQ-83). The new file does not stay when
/// it cannot be written or put in place.
pub fn remember_colors(dir: &DataDir, colors: Colors) -> io::Result<()> {
    let mut settings = read(dir).unwrap_or_default();
    settings.insert(COLORS.to_owned(), Value::from(colors.name()));
    let mut text = Vec::new();
    let indent = PrettyFormatter::with_indent(b" ");
    Value::Object(settings).serialize(&mut Serializer::with_formatter(&mut text, indent))?;
    let new = dir.path().join(format!("{SETTINGS_FILE}.new"));
    let written = dir
        .private_file(&format!("{SETTINGS_FILE}.new"))
        .and_then(|mut file| file.write_all(&text))
        .and_then(|()| fs::rename(&new, dir.path().join(SETTINGS_FILE)));
    if written.is_err() {
        let _ = fs::remove_file(&new);
    }
    written
}
