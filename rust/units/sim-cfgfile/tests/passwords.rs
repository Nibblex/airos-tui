//! `SIM_PASSWORDS` (E01-REQ-20.4): `sim_hash` gives Python's hash and remembers the password
//! behind it, which `passwords::password_of` finds again, as `Device.apply_backup` reads it; a
//! hash no `sim_hash` made has none. The expected hashes are Python's
//! (`"$1$simulated$" + hashlib.md5(p.encode()).hexdigest()[:22]`).

use airos_tui_sim_cfgfile::port::{cfg, parse_cfg, passwords, sim_hash};
use serde_json::json;

#[test]
fn sim_hash_remembers_each_password() {
    let cases = [
        ("ubnt", "$1$simulated$ba86f2bbe107c7c57eb5f2"),
        ("contraseña", "$1$simulated$4c882dcb24bcb1bc225391"),
    ];
    for (password, hash) in cases {
        assert_eq!(sim_hash(password.to_owned()).as_deref(), Ok(hash));
    }
    for (password, hash) in cases {
        assert_eq!(passwords::password_of(hash).as_deref(), Some(password));
    }
}

#[test]
fn a_hash_no_sim_hash_made_has_no_password() {
    assert_eq!(
        passwords::password_of("$1$simulated$0000000000000000000000"),
        None
    );
    assert_eq!(passwords::password_of(""), None);
}

#[test]
fn the_last_password_given_for_a_hash_wins() {
    passwords::remember("$1$test$same", "first");
    passwords::remember("$1$test$same", "second");
    assert_eq!(
        passwords::password_of("$1$test$same").as_deref(),
        Some("second")
    );
}

/// Native callers read `cfg::parse`'s map as it is; only the export escapes a dict that reads
/// like one of the bridge's markers.
#[test]
fn parse_is_the_map_and_parse_cfg_its_bridge_form() {
    let map = cfg::parse("$int=5\r\n");
    assert_eq!(serde_json::Value::Object(map), json!({"$int": "5"}));
    assert_eq!(
        parse_cfg("$int=5\r\n".to_owned()),
        Ok(json!({"$object": {"$int": "5"}}))
    );
    assert_eq!(parse_cfg("$foo=5\n".to_owned()), Ok(json!({"$foo": "5"})));
}
