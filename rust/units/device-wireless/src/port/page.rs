//! The Wireless page of both webs: its state, what saving it writes, and the keys that a change of it
//! needs.
//!
//! Each web is reproduced whole. `wireless_state` reads the configuration the way the web fills in
//! its page, and `wireless_save` writes what saving the page with that state writes. A change
//! (`plan_wireless`) is the difference between saving the page as it is and saving it with the change:
//! only the keys that depend on the change, with the values the web gives them, and none of the
//! defaults the web would also rewrite on its own. airOS 8 Gen3 boards (60 GHz) are not handled.

use std::collections::BTreeSet;

use airos_tui_core_config::port::config::{Config, Updates};
use airos_tui_core_validation::port::validation::v_ssid;
use serde_json::{Map, Value};

use super::tables::{ACL_KEY_RE, V6_PAGE_ORDER, V6_PAGES};
use super::text::{State, rules, uesc};
use super::{v6, v8};

/// The Wireless page as the web shows it.
pub fn wireless_state(
    cfg: &Config,
    flavor: Option<&str>,
    board: &Map<String, Value>,
) -> Result<State, String> {
    let (mut st, web) = if flavor == Some("v6") {
        (v6::state(cfg, board)?, "v6")
    } else {
        (v8::state(cfg, board)?, "v8")
    };
    st.insert("flavor".to_owned(), web.into());
    Ok(st)
}

/// `cfg` after saving the page with this state (airOS 8 saves everything at once, whatever `page`
/// is; the Python's is `link` if it is not given).
pub fn wireless_save(
    cfg: &Config,
    flavor: Option<&str>,
    board: &Map<String, Value>,
    st: &State,
    page: &str,
) -> Result<Config, String> {
    let mut saved = cfg.copy();
    if flavor == Some("v6") {
        v6::save(&mut saved, st, board, page)?;
    } else {
        v8::save(&mut saved, st, board)?;
    }
    Ok(saved)
}

/// `_v6_page`: the page of airOS 6 that has a field.
pub fn v6_page(key: &str) -> &'static str {
    let page = V6_PAGES.iter().find(|(_, fields)| fields.contains(&key));
    page.map_or("link", |(page, _)| page)
}

/// An SSID typed, as each web checks it (only its errors filter the rest of the page's: an SSID that
/// was already wrong must not let an empty one through).
pub fn ssid_problem(value: &str, flavor: Option<&str>) -> Option<String> {
    if flavor == Some("v8") {
        v_ssid(&uesc(value))
    } else {
        v_ssid(value)
    }
}

/// The state with the rules of its MAC ACL numbered from 1, as its dialog leaves them.
fn renumbered(mut st: State) -> Result<State, String> {
    let numbered = (1..).zip(rules(&st)?).map(|(i, rule)| {
        let mut rule = rule.clone();
        rule.insert("idx".to_owned(), i.into());
        Value::Object(rule)
    });
    let numbered = numbered.collect();
    st.insert("acl_rebuild".to_owned(), true.into());
    st.insert("acl_rules".to_owned(), numbered);
    Ok(st)
}

/// The keys that change when saving the page with these changes (`None` = delete).
pub fn plan_wireless(
    cfg: &Config,
    flavor: Option<&str>,
    board: &Map<String, Value>,
    changes: &State,
) -> Result<Updates, String> {
    let mut base = wireless_state(cfg, flavor, board)?;
    let mut new = base.clone();
    new.extend(changes.clone());
    let acl = changes.contains_key("acl_rules");
    if acl {
        (base, new) = (renumbered(base)?, renumbered(new)?);
    }
    let mut pages = vec!["link"];
    if flavor == Some("v6") && !changes.is_empty() {
        let changed: BTreeSet<&str> = changes.keys().map(|key| v6_page(key)).collect();
        pages = V6_PAGE_ORDER.to_vec();
        pages.retain(|page| changed.contains(page));
    }
    let mut out = Updates::new();
    for page in pages {
        let a = wireless_save(cfg, flavor, board, &base, page)?;
        let b = wireless_save(cfg, flavor, board, &new, page)?;
        let mut keys: BTreeSet<&str> = a.keys().chain(b.keys()).collect();
        if acl {
            keys.extend(cfg.keys().filter(|key| ACL_KEY_RE.is_match(key)));
        }
        for key in keys {
            // (its rules, numbered again from 1, against the device's own numbering: with gaps, the
            // same rule moves to another number)
            let changed = (acl && ACL_KEY_RE.is_match(key)) || a.get(key) != b.get(key);
            if changed && b.get(key) != cfg.get(key) {
                out.insert(key.to_owned(), b.get(key).map(str::to_owned));
            }
        }
    }
    Ok(out)
}
