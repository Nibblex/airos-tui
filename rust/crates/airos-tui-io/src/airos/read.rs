//! What every screen reads of an antenna: its status, its configuration, its board, its country's
//! channels, its limits, its test mode and its warnings.

use std::sync::Arc;

use airos_tui_core_config::port::config::{Flavor, int, looks_like_cfg};
use airos_tui_core_config::port::py::{self, Kind, py_int};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_limits::port::limits::{DeviceLimits, V6_CAPS_KEY, parse_kv};
use airos_tui_device_limits::port::regdomain::{Channel, parse_regdomain_v6, parse_regdomain_v8};
use serde_json::{Map, Value};

use super::{AirOS, Call, unless_failed};
use crate::error::{Error, of_unit};
use crate::http::Answer;
use crate::page::{BytesPattern, json_of, object_of};

/// What airOS 6's System page says of its radio and of its test mode.
static RADIO_CAPS: BytesPattern = BytesPattern::new(r"var radio_caps = (\d+);");
static TEST_MODE: BytesPattern = BytesPattern::new(r"var testmode = '([^']*)'");
static TIME_LEFT: BytesPattern = BytesPattern::new(r"var testtime_left = (\d+)");

/// The test mode of an antenna, as its web says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TestModeInfo {
    pub active: bool,
    /// The seconds until it goes back by itself, if it says them.
    pub time_left: Option<i64>,
}

/// `_int(info.get(name))`.
fn int_in(info: &Map<String, Value>, name: &str) -> Result<Option<i64>, Error> {
    of_unit(info.get(name).map_or(Ok(None), int))
}

/// The first group of a pattern in a page, as text.
fn found(pattern: &BytesPattern, page: &[u8]) -> Option<String> {
    let group = pattern.captures(page)?.get(1)?;
    Some(String::from_utf8_lossy(group.as_bytes()).into_owned())
}

/// Those channels, or none where there is not one.
fn some_channels(channels: Vec<Channel>) -> Option<Vec<Channel>> {
    Some(channels).filter(|channels| !channels.is_empty())
}

impl AirOS {
    /// `status`: `/status.cgi`.
    pub fn status(&self) -> Result<Map<String, Value>, Error> {
        let answer = self.request(&Call::get("/status.cgi"))?;
        let info = object_of(&answer)?.filter(|_| answer.status == 200);
        info.ok_or_else(|| {
            let status = Arg::Num(answer.status.to_string());
            Error::AirOS(tr(
                "status.cgi did not return valid data (HTTP {status}).",
                &[("status", status)],
            ))
        })
    }

    /// `get_config`: the text of its configuration. On airOS 8 it also tells whether a backup waits
    /// (`backup_loaded`): what it hands over then is that one.
    pub fn get_config(&self) -> Result<String, Error> {
        let path = if self.is_v8() {
            "/getcfg.cgi"
        } else {
            "/cfg.cgi"
        };
        let answer = self.request(&Call::get(path))?;
        let text = String::from_utf8_lossy(&answer.body).into_owned();
        if answer.status != 200 || !looks_like_cfg(&text) {
            let values = [
                ("path", Arg::Str(path)),
                ("status", Arg::Num(answer.status.to_string())),
            ];
            return Err(Error::AirOS(tr(
                "Could not read the configuration ({path} → HTTP {status}).",
                &values,
            )));
        }
        let modified = answer.header("X-Cfg-Modified") == Some("1");
        self.state().backup_loaded = self.is_v8() && modified;
        Ok(text)
    }

    /// The board that the login gave, with no request: airOS 8's does. None where it gave none, and
    /// `board_info` has to ask for it.
    pub fn given_board(&self) -> Option<Map<String, Value>> {
        let state = self.state();
        match py::kind(state.login_info.get("boardinfo")?) {
            Kind::Dict(info) => {
                let texts = info.iter().map(|(k, v)| (k.clone(), py::py_str(v).into()));
                Some(texts.collect())
            }
            Kind::Str(info) if info.contains('=') => Some(parse_kv(info)),
            _ => None,
        }
    }

    /// `board_info`: its board: its hardware's limits, its antennas, its widths of channel… airOS 8
    /// hands it over at the login; airOS 6 is asked for it, and for its radio's capabilities, which
    /// the limits of the distance need.
    pub fn board_info(&self) -> Result<Map<String, Value>, Error> {
        if let Some(board) = self.given_board() {
            return Ok(board);
        }
        let answer = self.request(&Call::get("/getboardinfo.sh"))?;
        let text = String::from_utf8_lossy(&answer.body);
        if answer.status != 200 || !text.contains("radio.") {
            return Ok(Map::new());
        }
        let mut info = parse_kv(&text);
        let page = self.request(&Call::get("/system.cgi"))?;
        if let Some(caps) = system_page(&page).and_then(|page| found(&RADIO_CAPS, page)) {
            info.insert(V6_CAPS_KEY.to_owned(), caps.into());
        }
        Ok(info)
    }

    /// `regdomain`: the channels that a country allows, with their highest EIRP. airOS 6 gives those of
    /// a width. None where they are not known; an empty list where airOS 6 names the country and has
    /// none at that width.
    pub fn regdomain(&self, cc: i64, bw: i64) -> Result<Option<Vec<Channel>>, Error> {
        if !self.is_v8() {
            let path = format!("/regdomain_by_country.cgi?country={cc}&chanbw={bw}");
            let answer = self.request(&Call::get(&path))?;
            let Some(info) = json_of(&answer.body)?.filter(|_| answer.status == 200) else {
                return Ok(None);
            };
            let Kind::List(lines) = py::kind(&info) else {
                return Ok(None);
            };
            let mut texts = lines.iter().filter_map(Value::as_str);
            let named = texts.any(|text| !py::py_strip(text).is_empty());
            let channels = parse_regdomain_v6(&info);
            return Ok(Some(channels).filter(|channels| named || !channels.is_empty()));
        }
        if let Some(channels) = self.own_channels(cc)? {
            return Ok(Some(channels));
        }
        let answer = self.request(&Call::get(&format!("/api/regdomain?cc={cc}")))?;
        let Some(info) = object_of(&answer)?.filter(|_| answer.status == 200) else {
            return Ok(None);
        };
        let channels = info.get("data").map_or(Ok(Vec::new()), parse_regdomain_v8);
        Ok(some_channels(of_unit(channels)?))
    }

    /// The channels that airOS 8 handed over at the login, if they are that country's.
    fn own_channels(&self, cc: i64) -> Result<Option<Vec<Channel>>, Error> {
        let state = self.state();
        let Some(channels) = state.login_info.get("rd").filter(|rd| py::truthy(rd)) else {
            return Ok(None);
        };
        if int_in(&state.login_info, "ccode")? != Some(cc) {
            return Ok(None);
        }
        Ok(some_channels(of_unit(parse_regdomain_v8(channels))?))
    }

    /// `device_limits`: its limits, which ask it for a country's channels when one of them needs
    /// them. They keep the client, so that both can be in one value (C16).
    pub fn device_limits(self: &Arc<Self>) -> Result<DeviceLimits<'static>, Error> {
        let flavor = match self.flavor {
            Some(Flavor::V6) => "v6",
            _ => "v8",
        };
        let board = Value::Object(self.board_info()?);
        let client = Arc::clone(self);
        let channels = move |cc, bw| client.regdomain(cc, bw).map_err(|error| error.to_unit());
        Ok(DeviceLimits::new(flavor, board, channels))
    }

    /// `test_mode_info`: whether a test goes on, and for how long. None where it cannot be told.
    pub fn test_mode_info(&self) -> Result<Option<TestModeInfo>, Error> {
        if self.is_v8() {
            let answer = self.request(&Call::get("/test_mode.cgi"))?;
            let Some(info) = object_of(&answer)?.filter(|_| answer.status == 200) else {
                return Ok(None);
            };
            let active = info.get("active").map(py::py_str).unwrap_or_default();
            return Ok(Some(TestModeInfo {
                active: ["1", "true"].contains(&active.to_lowercase().as_str()),
                time_left: int_in(&info, "time_left")?,
            }));
        }
        let answer = self.request(&Call::get("/system.cgi"))?;
        let Some(page) = system_page(&answer) else {
            return Ok(None);
        };
        let Some(mode) = found(&TEST_MODE, page) else {
            return Ok(Some(TestModeInfo {
                active: false,
                time_left: None,
            }));
        };
        let left = found(&TIME_LEFT, page).map(|left| py_int(&left));
        Ok(Some(TestModeInfo {
            active: mode == "on",
            time_left: of_unit(left.transpose())?,
        }))
    }

    /// `warnings`: `/api/warnings`, what airOS 8's web reads as it starts (an uploaded firmware that
    /// waits, a reboot by the ping watchdog…). Empty where the antenna does not say.
    pub fn warnings(&self) -> Result<Map<String, Value>, Error> {
        let Some(answer) = unless_failed(self.request(&Call::get("/api/warnings")))? else {
            return Ok(Map::new());
        };
        let info = object_of(&answer)?.filter(|_| answer.status == 200);
        Ok(info.unwrap_or_default())
    }

    /// `full_version`: airOS 8: its firmware's whole version, from the login
    /// (`WA.ar934x.v8.7.19…`), or empty.
    pub fn full_version(&self) -> String {
        let state = self.state();
        let version = state.login_info.get("fullVersion");
        let version = version.filter(|version| py::truthy(version));
        version.map(py::py_str).unwrap_or_default()
    }
}

/// airOS 6's System page, if it answered.
fn system_page(answer: &Answer) -> Option<&[u8]> {
    (answer.status == 200).then_some(&answer.body)
}
