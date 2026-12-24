//! Device discovery, CDP and LLDP.
//!
//! Both webs always save the first two keys together (airOS 6: services.cgi; airOS 8: its
//! DiscoveryModel), and regenerate the management ports that the DMZ keeps for the device, which
//! include UDP 10001 only while discovery is on (airOS 6: `cfg_update_dmz_mgmt()`; airOS 8: the WAN
//! model of the network page, which every save runs).

use airos_tui_core_config::port::config::{Config, Updates, gen3, merge, model_bool};
use airos_tui_core_config::port::py::{self, Pattern};

use super::dmz::dmz_mgmt_exceptions;
use super::value::{Fields, enabled, updates};

/// What udapi-bridge takes as a yes, in any case.
///
/// LLDP is not in either web: on airOS 8 (from 8.6; checked in 8.6.2, 8.7.0 and 8.7.19, not in 8.5.7
/// or airOS 6) udapi-bridge reads `discovery.lldp.status` from /tmp/system.cfg with
/// `kvfile_get_bool()`, and its default, when the key is missing, is on.
pub const LLDP_TRUE: [&str; 6] = ["1", "active", "enable", "enabled", "on", "true"];

static VERSION: Pattern = Pattern::new(r"\Av?(\d+)\.(\d+)");

/// airOS 8 does not offer discovery and CDP on airMAX Gen3 boards (feature.g3=1).
pub fn services_offered(flavor: Option<&str>, board: &Fields) -> Result<bool, String> {
    Ok(flavor == Some("v6") || !gen3(board)?)
}

/// Whether Ubiquiti discovery, and CDP, are on, as the Services page shows them. With the key
/// missing, discovery counts as on in both webs, and CDP as off on airOS 8 and as
/// `wireless.1.addmtikie` on airOS 6.
pub fn discovery_settings(cfg: &Config, flavor: Option<&str>) -> (bool, bool) {
    if flavor != Some("v6") {
        return (
            model_bool(cfg, "discovery.status", true),
            model_bool(cfg, "discovery.cdp.status", false),
        );
    }
    let some = |key| cfg.get(key).filter(|value| !value.is_empty());
    let cdp = some("discovery.cdp.status").or(some("wireless.1.addmtikie"));
    let discovery = some("discovery.status").is_none_or(|value| value == "enabled");
    (discovery, cdp == Some("enabled"))
}

/// Whether this firmware handles LLDP: airOS 8.6 or later (by the key if the version is unknown).
pub fn lldp_offered(flavor: Option<&str>, fw: &str, cfg: &Config) -> Result<bool, String> {
    if flavor == Some("v6") {
        return Ok(false);
    }
    match VERSION.captures(fw) {
        Some(found) => Ok((py::py_int(&found[1])?, py::py_int(&found[2])?) >= (8, 6)),
        None => Ok(cfg.contains("discovery.lldp.status")),
    }
}

/// LLDP as udapi-bridge reads it: on unless the key says otherwise.
pub fn lldp_enabled(cfg: &Config) -> bool {
    let value = cfg.get("discovery.lldp.status").map(str::to_lowercase);
    value.is_none_or(|value| LLDP_TRUE.contains(&value.as_str()))
}

/// What saving the Services page writes for these settings: both keys, and the DMZ management ports
/// regenerated with the new discovery state.
pub fn plan_discovery(
    cfg: &Config,
    flavor: Option<&str>,
    discovery: bool,
    cdp: bool,
) -> Result<Updates, String> {
    let mut up = updates([
        ("discovery.status", Some(enabled(discovery).to_owned())),
        ("discovery.cdp.status", Some(enabled(cdp).to_owned())),
    ]);
    let mut new = cfg.copy();
    merge(&mut new, &up);
    up.extend(dmz_mgmt_exceptions(&new, flavor)?);
    Ok(up)
}
