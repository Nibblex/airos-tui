//! The device's limits (`airos_tui/device/limits.py`): the calculation that each web makes in the
//! browser (power, country, channels, antenna) and the checks before applying.
//!
//! `DeviceLimits`, which takes a callback, does not cross the bridge, and the recording gives
//! `check_config` and `new_problems` no limits: `tests/limits.rs` compares both with the Python's
//! (AD-37). A message that the Python writes in pieces, one a line, is a `concat!` of the same
//! pieces: whole, gate's `literals` would take it for a recorded value.

use airos_tui_core_config::port::config::{Config, INT_RE, freqs, int, is_digits};
use airos_tui_core_config::port::py::{self, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_core_i18n::port::repr::repr;
use airos_tui_core_validation::port::validation::{Level, Problem, SERVICE_PORTS};
use airos_tui_device_network::port::problems::net_problems;
use serde_json::{Map, Value};

use super::regdomain::Channel;

/// The power's range when the device's limits cannot be read.
pub const GENERIC_TX_RANGE: (i64, i64) = (-10, 40);
/// Countries with FCC rules in the webs' calculation, airOS 8's and airOS 6's.
pub const FCC_V8: [i64; 3] = [124, 630, 840];
pub const FCC_V6: [i64; 15] = [
    84, 124, 2124, 188, 214, 222, 320, 340, 388, 484, 530, 591, 630, 780, 840,
];
pub const LICENSED_CC: i64 = 511;
/// airOS 6: the key under which the client adds the radio's capabilities to the board.
pub const V6_CAPS_KEY: &str = "radio.1.caps";
/// The ports that airOS 8 keeps for itself (`PortsUsedBySystem` in its web).
pub const SYSTEM_PORTS: [(i64, &str); 3] = [
    (50841, "airView"),
    (53762, n_("speed test")),
    (61780, "ubridge"),
];

static ANTENNA_ID: Pattern = Pattern::new(r"\Aradio\.1\.antenna\.(\d+)\.id\n?\z");
static ANTENNA_ID_WHOLE: Pattern = Pattern::new(r"\A(?:radio\.1\.antenna\.(\d+)\.id)\z");

/// The callback that reads a country's channels at a width: `None` where they are not known.
pub type Fetch<'a> = Box<dyn FnMut(i64, i64) -> Result<Option<Vec<Channel>>, String> + 'a>;

/// What the callback gave for each country and width (airOS 8: width 0).
type Cache = Vec<((i64, i64), Option<Vec<Channel>>)>;

/// `parse_kv`: the `key=value` lines of a text, without the space around either.
pub fn parse_kv(text: &str) -> Map<String, Value> {
    let mut out = Map::new();
    for line in text.replace('\r', "").split('\n') {
        if let Some((k, v)) = line.split_once('=')
            && !py::py_strip(k).is_empty()
        {
            out.insert(py::py_strip(k).to_owned(), py::py_strip(v).into());
        }
    }
    out
}

/// `_sample`: the values, or the first `n - 1` and the last of them.
pub fn sample(values: &[i64], n: i64) -> Result<String, String> {
    let join = |values: &[i64]| {
        let texts: Vec<String> = values.iter().map(i64::to_string).collect();
        texts.join(", ")
    };
    let len = values.len() as i128;
    if len <= i128::from(n) {
        return Ok(join(values));
    }
    let end = i128::from(n) - 1;
    let end = if end < 0 { (len + end).max(0) } else { end };
    let Some(last) = values.last() else {
        return Err("IndexError: list index out of range".to_owned());
    };
    Ok(format!("{}, … {last}", join(&values[..end as usize])))
}

/// `int(v)` of a configuration's text, `None` where it raises (`_int`).
fn int_at(cfg: &Config, key: &str) -> Option<i64> {
    cfg.get(key).and_then(|v| py::py_int(v).ok())
}

/// `_int(board.get(key))`.
fn int_in(board: &Map<String, Value>, key: &str) -> Result<Option<i64>, String> {
    board.get(key).map_or(Ok(None), int)
}

/// `cfg.get(key) or ""`, lower-cased.
fn lower(cfg: &Config, key: &str) -> String {
    cfg.get(key).unwrap_or_default().to_lowercase()
}

/// An antenna of board.info, as `board_antennas` gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Antenna {
    pub id: i64,
    /// Its name, or `""`: board.info's value as it is.
    pub name: Value,
    pub gain: i64,
    pub builtin: bool,
    pub band: i64,
}

/// `board_antennas`: the antennas of board.info (`radio.1.antenna.N.*`), in the order of N.
pub fn board_antennas(board: &Map<String, Value>) -> Result<Vec<Antenna>, String> {
    // (N's digits, any script's, read as `int()` reads them: in order of their number)
    let mut numbers = Vec::new();
    for key in board.keys() {
        if let Some(found) = ANTENNA_ID.captures(key) {
            numbers.push(py::int_str(&found[1])?);
        }
    }
    numbers.sort_by(|a, b| (a.len(), a).cmp(&(b.len(), b)));
    numbers.dedup();
    let mut out = Vec::new();
    for n in numbers {
        let at = |field: &str| int_in(board, &format!("radio.1.antenna.{n}.{field}"));
        let Some(id) = at("id")? else {
            continue;
        };
        let name = board.get(&format!("radio.1.antenna.{n}.name"));
        let name = name.filter(|name| py::truthy(name)).cloned();
        out.push(Antenna {
            id,
            name: name.unwrap_or_else(|| "".into()),
            gain: at("gain")?.unwrap_or(0),
            builtin: at("builtin")? == Some(1),
            band: at("band")?.unwrap_or(0),
        });
    }
    Ok(out)
}

/// `v6_active_antenna`: airOS 6's `get_active_antenna()`, as its link page shows it: the antenna
/// and its gain. The configured gain goes to the board's antenna nearest to it.
pub fn v6_active_antenna(cfg: &Config, board: &Map<String, Value>) -> Result<(i64, i64), String> {
    let ants = board_antennas(board)?;
    let def_id = int_in(board, "radio.1.def_antenna")?;
    // (`_int(v) if v else None` is `_int(v)` of a text)
    let gain_cfg = int_at(cfg, "radio.1.antenna.gain");
    let id_cfg = int_at(cfg, "radio.1.antenna.id");
    if let Some(gain_cfg) = gain_cfg.filter(|&gain| gain != -1) {
        let idx = id_cfg.filter(|&id| id != -1).unwrap_or(def_id.unwrap_or(0));
        // (none, too)
        if ants.len() <= 1 && !ants.iter().any(|a| a.builtin) {
            return Ok((idx, gain_cfg));
        }
        let distance = |a: &&Antenna| (i128::from(a.gain) - i128::from(gain_cfg)).abs();
        let best = ants.iter().map(|a| distance(&a)).min();
        let near: Vec<&Antenna> = ants.iter().filter(|a| Some(distance(a)) == best).collect();
        let same = near.iter().find(|a| a.id == idx && a.gain == gain_cfg);
        if let Some(pick) = same.or(near.first()) {
            return Ok((pick.id, pick.gain));
        }
    }
    for idx in [id_cfg, def_id].into_iter().flatten() {
        // (a dict by id: the last of an id)
        let found = ants.iter().rev().find(|a| a.id == idx);
        if let Some(ant) = found.filter(|_| idx != -1) {
            return Ok((idx, ant.gain));
        }
    }
    Ok((0, 0))
}

/// What `power_limit` gives: `legal` or `note`, and `low`, where the calculation gives less than
/// the device's minimum (`max` is then that minimum, as the web's slider has it; airOS 8 warns
/// before saving).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerLimit {
    pub min: i64,
    pub hw_max: i64,
    pub max: i64,
    pub legal: Option<String>,
    pub note: Option<String>,
    pub low: bool,
}

/// What `context` gives the calculations.
struct Context {
    cc: i64,
    bw: i64,
    band: String,
    obey: bool,
    known: bool,
    chans: Vec<Channel>,
    is_ap: bool,
    freq: i64,
    center: i64,
    scan: Option<Vec<i64>>,
}

/// `DeviceLimits`: the hardware's limits (board.info) and the country's (regdomain), as the web
/// uses them.
pub struct DeviceLimits<'a> {
    pub flavor: String,
    pub board: Value,
    fetch: Fetch<'a>,
    cache: Cache,
}

impl<'a> DeviceLimits<'a> {
    /// The limits of a device, which reads a country's channels with `fetch`. An error of
    /// `airos_tui.core.errors.AirOSError` or one of its subclasses means channels not known;
    /// any other goes up and is asked again at the next call.
    pub fn new(
        flavor: &str,
        board: Value,
        fetch: impl FnMut(i64, i64) -> Result<Option<Vec<Channel>>, String> + 'a,
    ) -> Self {
        let fetch = Box::new(fetch);
        let (flavor, cache) = (flavor.to_owned(), Vec::new());
        Self {
            flavor,
            board,
            fetch,
            cache,
        }
    }

    /// The board, or Python's error for the `attribute` of what is no dict.
    fn board(&self, attribute: &str) -> Result<&Map<String, Value>, String> {
        match py::kind(&self.board) {
            py::Kind::Dict(map) => Ok(map),
            _ => Err(format!(
                "AttributeError: '{}' object has no attribute '{attribute}'",
                py::py_type(&self.board)
            )),
        }
    }

    pub fn tx_range(&self) -> Result<Option<(i64, i64)>, String> {
        let board = self.board("get")?;
        let Some(hi) = int_in(board, "radio.1.txpower.max")?.filter(|&hi| hi >= 1) else {
            return Ok(None);
        };
        let lo = int_in(board, "radio.1.txpower.min")?;
        Ok(Some((lo.unwrap_or(GENERIC_TX_RANGE.0), hi)))
    }

    pub fn supported_bw(&self) -> Result<Vec<i64>, String> {
        let raw = self.board("get")?.get("radio.1.chanbw");
        let raw = match raw.filter(|raw| py::truthy(raw)) {
            None => String::new(),
            Some(Value::String(raw)) => raw.replace('"', ""),
            Some(other) => {
                let kind = py::py_type(other);
                return Err(format!(
                    "AttributeError: '{kind}' object has no attribute 'replace'"
                ));
            }
        };
        let mut found = Vec::new();
        for x in raw.split(',').filter(|x| is_digits(py::py_strip(x))) {
            found.push(py::py_int(x)?);
        }
        found.sort_unstable();
        found.dedup();
        Ok(found)
    }

    /// The antenna gain that its web counts for the legal limit, and where it comes from. On
    /// airOS 6, its link page's: the board's antenna that the configured gain goes to (a stale
    /// gain in the configuration is not the one it counts).
    pub fn antenna_gain(&self, cfg: &Config) -> Result<(i64, String), String> {
        if self.flavor == "v6" {
            let board = self.board("get")?;
            let (ant_id, gain) = v6_active_antenna(cfg, board)?;
            let ants = board_antennas(board)?;
            let ant = ants.iter().find(|a| a.id == ant_id);
            if ant.is_some_and(|ant| ant.builtin || ant.gain == gain) {
                return Ok((gain, tr("device antenna", &[])));
            }
            if cfg
                .get("radio.1.antenna.gain")
                .is_some_and(|v| !v.is_empty())
            {
                return Ok((gain, tr("configured", &[])));
            }
            return Ok((gain, tr("unknown, 0 assumed", &[])));
        }
        if let Some(gain) = int_at(cfg, "radio.1.antenna.gain").filter(|&gain| gain >= 0) {
            return Ok((gain, tr("configured", &[])));
        }
        let mut ant_id = int_at(cfg, "radio.1.antenna.id");
        if ant_id.is_none_or(|id| id < 0) {
            ant_id = int_in(self.board("get")?, "radio.1.def_antenna")?;
        }
        let board = self.board("items")?;
        for (k, v) in board {
            let Some(found) = ANTENNA_ID_WHOLE.captures(k) else {
                continue;
            };
            if ant_id.is_some() && int(v)? == ant_id {
                let key = format!("radio.1.antenna.{}.gain", &found[1]);
                if let Some(gain) = int_in(board, &key)? {
                    return Ok((gain, tr("device antenna", &[])));
                }
            }
        }
        Ok((0, tr("unknown, 0 assumed", &[])))
    }

    /// The cable loss that its web counts: on airOS 6 none with a built-in antenna (its page
    /// disables that field), whatever the configuration keeps.
    pub fn cable_loss(&self, cfg: &Config) -> Result<i64, String> {
        if self.flavor == "v6" {
            let board = self.board("get")?;
            let (ant_id, _) = v6_active_antenna(cfg, board)?;
            if board_antennas(board)?
                .iter()
                .any(|a| a.id == ant_id && a.builtin)
            {
                return Ok(0);
            }
        }
        Ok(int_at(cfg, "radio.1.cable.loss").unwrap_or(0))
    }

    pub fn country(&self, cfg: &Config) -> Result<i64, String> {
        for key in ["radio.1.countrycode", "radio.countrycode"] {
            if let Some(cc) = int_at(cfg, key).filter(|&cc| cc != 0) {
                return Ok(cc);
            }
        }
        let cc = int_in(self.board("get")?, "radio.1.ccode")?;
        Ok(cc.filter(|&cc| cc != 0).unwrap_or(840))
    }

    /// The frequency list: `radio.1.scan_list` on airOS 8, `wireless.1.scan_list` on 6.
    pub fn scan_prefix(&self) -> &'static str {
        if self.flavor == "v6" {
            "wireless.1.scan_list"
        } else {
            "radio.1.scan_list"
        }
    }

    pub fn bandwidth(&self, cfg: &Config) -> i64 {
        let ieee = lower(cfg, "radio.1.ieee_mode");
        // (11naht40plus and 11naht40minus)
        if self.flavor == "v6" && ieee.chars().skip(6).take(2).eq("40".chars()) {
            return 40;
        }
        match int_at(cfg, "radio.1.chanbw").filter(|&bw| bw != 0) {
            Some(bw) => bw,
            None if self.flavor != "v6" => 20,
            // airOS 6 with none (its factory configuration): link.cgi asks the radio, and it
            // shows a station's 20 as 40 (Automatic 20/40)
            None if lower(cfg, "radio.1.mode") == "master" => 20,
            None => 40,
        }
    }

    /// The country's channels at that width (on airOS 6; airOS 8 gives them all): `None` where
    /// they are not known, an empty list where there are none.
    pub fn channels(&mut self, cc: i64, bw: i64) -> Result<Option<Vec<Channel>>, String> {
        let key = (cc, if self.flavor == "v6" { bw } else { 0 });
        if let Some((_, known)) = self.cache.iter().find(|(at, _)| *at == key) {
            return Ok(known.clone());
        }
        let known = match (self.fetch)(cc, bw) {
            Ok(known) => known,
            Err(error) if airos_error(&error) => None,
            Err(error) => return Err(error),
        };
        self.cache.push((key, known.clone()));
        Ok(known)
    }

    fn context(&mut self, cfg: &Config) -> Result<Context, String> {
        let (cc, bw) = (self.country(cfg)?, self.bandwidth(cfg));
        let ieee = lower(cfg, "radio.1.ieee_mode");
        let or = |key, default| cfg.get(key).filter(|v| !v.is_empty()).unwrap_or(default);
        let (obey, mut band) = if self.flavor == "v8" {
            let band = if ieee.starts_with("11ng") { "G" } else { "A" };
            (or("radio.1.reg_obey", "enabled") == "enabled", band)
        } else {
            // (with country 764 its page always calculates it, force_obey_regulatory(): its
            // power slider too, as the Wireless menu shows it, whatever the keys say)
            let obey = cc == 764
                || (or("radio.1.reg_obey", "disabled") == "enabled"
                    && or("radio.1.obey", "enabled") == "enabled");
            let head: String = ieee.chars().take(6).collect();
            let band = match ieee.as_str() {
                _ if head == "11naht" => "A",
                "a" => "A",
                "b" => "B",
                _ => "G",
            };
            (obey, band)
        };
        let raw = self.channels(cc, bw)?;
        let known = raw.is_some();
        let every = raw.unwrap_or_default();
        // (ieee_mode=auto, say)
        if let Some(first) = every.first()
            && !every.iter().any(|c| c.band == band)
        {
            band = if every.iter().any(|c| c.band == "A") {
                "A"
            } else {
                &first.band
            };
        }
        let band = band.to_owned();
        let prefix = self.scan_prefix();
        let scan = (cfg.get(&format!("{prefix}.status")) == Some("enabled"))
            .then(|| freqs(cfg.get(&format!("{prefix}.channels"))));
        let chans = every
            .iter()
            .filter(|c| c.band == band && c.bw == bw && (c.obey_ok || !obey));
        let chans = chans.cloned().collect();
        let freq = int_at(cfg, "radio.1.freq").unwrap_or(0);
        let center = int_at(cfg, "radio.1.center.1.freq").unwrap_or(0);
        let is_ap = lower(cfg, "radio.1.mode") == "master";
        Ok(Context {
            cc,
            bw,
            band,
            obey,
            known,
            chans,
            is_ap,
            freq,
            center,
            scan,
        })
    }

    /// The power's limits; `None` without the hardware's.
    pub fn power_limit(&mut self, cfg: &Config) -> Result<Option<PowerLimit>, String> {
        let Some((lo, hi)) = self.tx_range()? else {
            return Ok(None);
        };
        let mut res = PowerLimit {
            min: lo,
            hw_max: hi,
            max: hi,
            legal: None,
            note: None,
            low: false,
        };
        let ctx = self.context(cfg)?;
        let (cc, band, freq) = (ctx.cc, ctx.band.as_str(), ctx.freq);
        let note = |msgid: &str| tr(msgid, &[]);
        if !ctx.obey {
            res.note = Some(note("the EIRP calculation is disabled (radio.1.reg_obey)"));
            return Ok(Some(res));
        }
        if cc == LICENSED_CC {
            res.note = Some(note(
                r#""Licensed" country: the web applies no legal limit"#,
            ));
            return Ok(Some(res));
        }
        if self.flavor == "v6"
            && ([124, 2124].contains(&cc) || ([840, 630].contains(&cc) && band == "A"))
        {
            let unii = self.board("get")?.get("board.fcc_unii_activated");
            let unii = unii.is_some_and(|unii| unii.as_str() == Some("1"));
            if !((band == "A" && freq < 5730) || ([840, 630, 2124].contains(&cc) && unii)) {
                res.note = Some(note("on this channel the web applies no legal limit"));
                return Ok(Some(res));
            }
        }
        let chans = &ctx.chans;
        if chans.is_empty() {
            let values = [
                ("cc", Arg::Num(cc.to_string())),
                ("bw", Arg::Num(ctx.bw.to_string())),
            ];
            res.note = Some(if ctx.known {
                tr(
                    "Country {cc} has no {bw} MHz channels for this device.",
                    &values,
                )
            } else {
                tr("I could not read the channels allowed in the country", &[])
            });
            return Ok(Some(res));
        }
        let permissive = || tr("the most permissive channel of the country", &[]);
        let (matched, place): (Vec<&Channel>, String) = if ctx.is_ap && freq != 0 {
            let fits = |c: &&Channel| {
                c.control == freq
                    && (self.flavor == "v6" || ctx.center == 0 || c.center == ctx.center)
            };
            let matched: Vec<&Channel> = chans.iter().filter(fits).collect();
            let place = if matched.is_empty() {
                permissive()
            } else {
                format!("{freq} MHz")
            };
            (matched, place)
        } else {
            let scan = ctx.scan.as_deref().unwrap_or_default();
            let matched: Vec<&Channel> =
                chans.iter().filter(|c| scan.contains(&c.control)).collect();
            let listed = || tr("your frequency list", &[]);
            let place = if matched.is_empty() {
                permissive()
            } else {
                listed()
            };
            (matched, place)
        };
        let pool: Vec<&Channel> = if matched.is_empty() {
            chans.iter().collect()
        } else {
            matched
        };
        // (Python's max(): the first of the largest; a NaN first stays)
        let mut eirp = pool.first().map_or(f64::NAN, |c| c.eirp);
        for c in &pool {
            if c.eirp > eirp {
                eirp = c.eirp;
            }
        }
        let (gain, gain_src) = self.antenna_gain(cfg)?;
        let loss = self.cable_loss(cfg)?;
        let num = |n: i64| Arg::Num(n.to_string());
        let shown = fmt_g(eirp);
        let values = [
            ("eirp", Arg::Str(&shown)),
            ("where", Arg::Str(&place)),
            ("gain", num(gain)),
            ("source", Arg::Str(&gain_src)),
            ("loss", num(loss)),
        ];
        let mut formula = tr(
            concat!(
                "EIRP {eirp} dBm on {where} − antenna {gain} dBi ({source}) + cable ",
                "{loss} dB"
            ),
            &values,
        );
        let excluded: &[i64] = if self.flavor == "v8" {
            &[124]
        } else {
            &[124, 2124]
        };
        let fcc = self.fcc()?.contains(&cc) && !excluded.contains(&cc) && band == "G" && gain >= 6;
        // (the limit's floor, and the limit as `f"{limit:g}"` writes it)
        let (floor, limit) = if fcc {
            let values = [("loss", num(loss)), ("gain", num(gain))];
            formula = tr(
                "2.4 GHz FCC rule: 32 + cable {loss} − antenna {gain}/3",
                &values,
            );
            let limit = 32 + i128::from(loss) - third(gain).ceil() as i128;
            (limit, limit as f64)
        } else {
            let limit = eirp - gain as f64 + loss as f64;
            (py::finite(limit)?.floor() as i128, limit)
        };
        res.max = floor.min(i128::from(hi)).max(i128::from(lo)) as i64;
        res.low = floor < i128::from(lo);
        let shown = fmt_g(limit);
        let values = [
            ("max", num(res.max)),
            ("limit", Arg::Str(&shown)),
            ("formula", Arg::Str(&formula)),
            ("cc", num(cc)),
        ];
        res.legal = Some(if res.low {
            tr(
                concat!(
                    "{max} dBm, the minimum of the device (the calculation gives ",
                    "{limit} dBm: {formula}), country {cc}"
                ),
                &values,
            )
        } else {
            tr("{max} dBm = {formula}, country {cc}", &values)
        });
        Ok(Some(res))
    }

    /// `FCC_COUNTRIES[self.flavor]`.
    fn fcc(&self) -> Result<&'static [i64], String> {
        match self.flavor.as_str() {
            "v8" => Ok(&FCC_V8),
            "v6" => Ok(&FCC_V6),
            other => Err(format!("KeyError: {}", repr(other))),
        }
    }

    pub fn freq_problems(&mut self, cfg: &Config) -> Result<Vec<Problem>, String> {
        let mut out = Vec::new();
        let num = |n: i64| Arg::Num(n.to_string());
        let bws = self.supported_bw()?;
        let bw_cfg = int_at(cfg, "radio.1.chanbw").filter(|&bw| bw != 0);
        if let Some(bw_cfg) = bw_cfg.filter(|bw| !bws.is_empty() && !bws.contains(bw)) {
            let supported: Vec<String> = bws.iter().map(i64::to_string).collect();
            let supported = supported.join(", ");
            let values = [("bw", num(bw_cfg)), ("supported", Arg::Str(&supported))];
            let msg = tr(
                concat!(
                    "This device has no {bw} MHz channels (it supports ",
                    "{supported} MHz)."
                ),
                &values,
            );
            out.push(warning("radio.1.chanbw", msg));
        }
        let ctx = self.context(cfg)?;
        if !ctx.known {
            return Ok(out);
        }
        let (bw, cc, chans) = (ctx.bw, ctx.cc, &ctx.chans);
        if chans.is_empty() {
            let values = [("cc", num(cc)), ("bw", num(bw))];
            let msg = tr(
                "Country {cc} has no {bw} MHz channels for this device.",
                &values,
            );
            out.push(warning("radio.1.chanbw", msg));
            return Ok(out);
        }
        let controls = sorted(chans.iter().map(|c| c.control));
        let freq = ctx.freq;
        if ctx.is_ap && freq != 0 && !controls.contains(&freq) {
            let sample = sample(&controls, 6)?;
            let values = [
                ("freq", num(freq)),
                ("bw", num(bw)),
                ("cc", num(cc)),
                ("sample", Arg::Str(&sample)),
            ];
            let msg = tr(
                concat!(
                    "{freq} MHz is not among the frequencies the web offers with ",
                    "{bw} MHz in country {cc} ({sample})."
                ),
                &values,
            );
            out.push(warning("radio.1.freq", msg));
        } else if self.flavor == "v8" && ctx.is_ap && freq != 0 && ctx.center != 0 {
            let centers = sorted(chans.iter().filter(|c| c.control == freq).map(|c| c.center));
            if !centers.contains(&ctx.center) {
                let texts: Vec<String> = centers.iter().map(i64::to_string).collect();
                let centers = texts.join(&format!(" {} ", tr("or", &[])));
                let values = [
                    ("freq", num(freq)),
                    ("bw", num(bw)),
                    ("centers", Arg::Str(&centers)),
                    ("center", num(ctx.center)),
                ];
                let msg = tr(
                    concat!(
                        "With {freq} MHz and {bw} MHz, the center frequency ",
                        "should be {centers} MHz, not {center} MHz."
                    ),
                    &values,
                );
                out.push(warning("radio.1.center.1.freq", msg));
            }
        }
        let scan = ctx.scan.unwrap_or_default();
        let bad: Vec<i64> = scan.into_iter().filter(|f| !controls.contains(f)).collect();
        if !bad.is_empty() {
            let sample = sample(&bad, 6)?;
            let values = [
                ("cc", num(cc)),
                ("bw", num(bw)),
                ("sample", Arg::Str(&sample)),
            ];
            let msg = tr(
                concat!(
                    "Some frequencies of the list are not allowed by country ",
                    "{cc} with {bw} MHz: {sample}."
                ),
                &values,
            );
            out.push(warning(&format!("{}.channels", self.scan_prefix()), msg));
        }
        Ok(out)
    }

    pub fn freq_hint(&mut self, cfg: &Config) -> Result<String, String> {
        let ctx = self.context(cfg)?;
        if ctx.chans.is_empty() {
            return Ok(String::new());
        }
        let sample = sample(&sorted(ctx.chans.iter().map(|c| c.control)), 12)?;
        let num = |n: i64| Arg::Num(n.to_string());
        let values = [
            ("bw", num(ctx.bw)),
            ("cc", num(ctx.cc)),
            ("sample", Arg::Str(&sample)),
        ];
        let msgid = "Frequencies the web offers with {bw} MHz in country {cc}: {sample}.";
        Ok(tr(msgid, &values))
    }
}

/// Whether an error is `airos_tui.core.errors.AirOSError` or one of its subclasses.
fn airos_error(error: &str) -> bool {
    let class = error.split(':').next().unwrap_or_default();
    let class = class.strip_prefix("airos_tui.core.errors.");
    class.is_some_and(|class| ["AirOSError", "AuthError", "SetupRefused"].contains(&class))
}

/// `sorted({...})`.
fn sorted(values: impl Iterator<Item = i64>) -> Vec<i64> {
    let mut values: Vec<i64> = values.collect();
    values.sort_unstable();
    values.dedup();
    values
}

fn warning(key: &str, msg: String) -> Problem {
    let (level, key) = (Level::Warning, key.to_owned());
    Problem { level, key, msg }
}

fn error(key: &str, msg: String) -> Problem {
    let (level, key) = (Level::Error, key.to_owned());
    Problem { level, key, msg }
}

/// `gain / 3`, rounded once as Python's division of two ints is: past 2**53, the nearest of the
/// floats beside the rough one, by an exact count.
fn third(gain: i64) -> f64 {
    let rough = gain as f64 / 3.0;
    if gain.unsigned_abs() <= 1 << 53 {
        return rough;
    }
    // (those floats are halves at least: twice one is a whole number)
    let off = |x: f64| (3 * (2.0 * x) as i128 - 2 * i128::from(gain)).abs();
    let near = [rough.next_down(), rough, rough.next_up()];
    let best = near.into_iter().min_by_key(|&x| (off(x), x.to_bits() & 1));
    best.unwrap_or(rough)
}

/// `f"{x:g}"`: six significant digits, an exponent outside 1e-4 to 1e6, no zeros at the end.
pub fn fmt_g(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_owned();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_owned();
    }
    let trim = |text: String| {
        if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            text
        }
    };
    let scientific = format!("{x:.5e}");
    let (digits, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if (-4..6).contains(&exponent) {
        let places = (5 - exponent) as usize;
        trim(format!("{x:.places$}"))
    } else {
        let sign = if exponent < 0 { '-' } else { '+' };
        let digits = trim(digits.to_owned());
        format!("{digits}e{sign}{:02}", exponent.unsigned_abs())
    }
}

/// `check_config`: what the web would not let you save (`error`) or would warn about
/// (`warning`).
pub fn check_config(
    cfg: &Config,
    mut limits: Option<&mut DeviceLimits>,
) -> Result<Vec<Problem>, String> {
    let mut out = Vec::new();
    let num = |n: i64| Arg::Num(n.to_string());
    if let Some(raw) = cfg.get("radio.1.txpower").filter(|raw| !raw.is_empty()) {
        // (not " 20" or "1_0")
        let power = if INT_RE.is_match(raw) {
            Some(py::int_str(raw)?)
        } else {
            None
        };
        let pl = match limits.as_deref_mut() {
            Some(limits) => limits.power_limit(cfg)?,
            None => None,
        };
        let key = "radio.1.txpower";
        match (power, pl) {
            (None, _) => out.push(error(
                key,
                tr("The power must be a whole number in dBm.", &[]),
            )),
            (Some(digits), None) => {
                let (lo, hi) = GENERIC_TX_RANGE;
                if !(lo..=hi).contains(&py::saturated(&digits)) {
                    let values = [
                        ("power", Arg::Str(&digits)),
                        ("lo", num(lo)),
                        ("hi", num(hi)),
                    ];
                    let msg = tr(
                        concat!(
                            "{power} dBm is outside the generic range ({lo} to {hi} ",
                            "dBm); I could not read this device's limits."
                        ),
                        &values,
                    );
                    out.push(error(key, msg));
                }
            }
            (Some(digits), Some(pl)) => {
                let power = py::saturated(&digits);
                let legal = pl.legal.as_deref().unwrap_or("None");
                let values = [
                    ("power", Arg::Str(&digits)),
                    ("legal", Arg::Str(legal)),
                    ("min", num(pl.min)),
                    ("max", num(pl.max)),
                ];
                if !(pl.min <= power && power <= pl.hw_max) {
                    let values = [
                        ("min", num(pl.min)),
                        ("max", num(pl.hw_max)),
                        ("power", Arg::Str(&digits)),
                    ];
                    let msg = tr(
                        concat!(
                            "This device supports {min} to {max} dBm; {power} dBm is out ",
                            "of range."
                        ),
                        &values,
                    );
                    out.push(error(key, msg));
                // (both webs refuse to save it)
                } else if power > pl.max {
                    let msg = tr(
                        concat!(
                            "{power} dBm exceeds the legal limit the web calculates: ",
                            "{legal}. The web does not allow it: the power must be ",
                            "between {min} and {max} dBm."
                        ),
                        &values,
                    );
                    out.push(error(key, msg));
                // (its checkEirp(), when saving)
                } else if pl.low && limits.as_ref().is_some_and(|l| l.flavor == "v8") {
                    let msg = tr(
                        concat!(
                            "The legal limit is below the minimum power of this device: ",
                            "{legal}. The power may exceed the maximum EIRP; the web ",
                            "asks before saving (EIRP Warning)."
                        ),
                        &values,
                    );
                    out.push(warning(key, msg));
                }
            }
        }
    }
    if let Some(limits) = limits.as_deref_mut() {
        out.extend(limits.freq_problems(cfg)?);
    }
    let v8 = limits.as_ref().is_some_and(|limits| limits.flavor == "v8");
    let mut used: Vec<(i64, &str)> = Vec::new();
    for (key, status_key) in SERVICE_PORTS {
        let Some(port) = int_at(cfg, key) else {
            continue;
        };
        if cfg.get(status_key) == Some("disabled") {
            continue;
        }
        if let Some((_, other)) = used.iter().find(|(at, _)| *at == port) {
            let values = [
                ("key", Arg::Str(key)),
                ("other", Arg::Str(other)),
                ("port", num(port)),
            ];
            let msg = tr(
                concat!(
                    "{key} and {other} use the same port ({port}): ",
                    "one of the two services would not start."
                ),
                &values,
            );
            out.push(error(key, msg));
        } else {
            used.push((port, key));
        }
        let system = SYSTEM_PORTS.iter().find(|(at, _)| *at == port);
        if let Some((_, name)) = system.filter(|_| v8) {
            let name = tr(name, &[]);
            let values = [("port", num(port)), ("name", Arg::Str(&name))];
            let msg = tr(
                concat!("Port {port} is used by the device itself ", "({name})."),
                &values,
            );
            out.push(warning(key, msg));
        }
    }
    let flavor = limits.as_ref().map(|limits| limits.flavor.as_str());
    out.extend(net_problems(cfg, flavor)?);
    Ok(out)
}

/// `new_problems`: the problems of `cand` that `base` did not have (those that the change brings).
pub fn new_problems(
    base: &Config,
    cand: &Config,
    mut limits: Option<&mut DeviceLimits>,
) -> Result<Vec<Problem>, String> {
    let before = check_config(base, limits.as_deref_mut())?;
    let after = check_config(cand, limits)?;
    Ok(after.into_iter().filter(|p| !before.contains(p)).collect())
}
