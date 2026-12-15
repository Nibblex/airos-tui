//! airOS 8's maintenance in-process, on 127.0.0.170 to 127.0.0.191 (story 1.7's matrix): a
//! backup from one simulator applied on another, the update check, download and release notes,
//! the flash (at once and on a timer), the first setup (a backup's too, on a device with the
//! factory password), the setup flags and the emergency notice (through the command line too),
//! the passwords, the management radio, the factory reset and the support file; and the matchers
//! written by hand against the Python simulator's regexes, through `python3 -I`.

mod common;

use std::io::Read as _;
use std::thread::{sleep, spawn};
use std::time::Duration;

use airos_tui_sim::clock;
use airos_tui_sim::device::{Device, Int, Setup};
use airos_tui_sim_data::port::py::{self, DEFAULT_SEPARATORS};
use common::*;
use md5::{Digest, Md5};
use serde_json::{Value, json};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// `json.dumps(value)`: what the simulator's answer must be, keys in order (or the error, which
/// no answer equals).
fn dumps(value: &Value) -> String {
    py::dumps(value, DEFAULT_SEPARATORS).unwrap_or_else(|e| e)
}

fn status_of(at: &str, session: &Session) -> R<Value> {
    request(at, "GET", "/status.cgi", "", Some(session))?.json()
}

#[test]
fn a_backup_goes_to_another_simulator_and_its_password_logs_in() -> R<()> {
    let mut a = make("127.0.0.170");
    a.user = "admin";
    a.password = "Alpha-Pass-1";
    let (_, a) = start(a)?;
    let mut b = make("127.0.0.171");
    b.restart = 0.6;
    let (shared_b, b) = start(b)?;
    let (a, b) = (a.to_string(), b.to_string());
    let sa = login_with(&a, "username=admin&password=Alpha-Pass-1")?;
    let backup = request(&a, "GET", "/cfg.cgi", "", Some(&sa))?;
    assert_eq!(backup.status, 200);
    assert_eq!(
        backup.header("Content-Type"),
        Some("text/plain; charset=utf-8")
    );
    assert_eq!(
        backup.header("Content-Disposition"),
        Some("attachment; filename=\"WA-68D79A98FBFF.cfg\"")
    );
    // its first part: the time, the firmware, the board and their md5, each behind a `#`
    let lines: Vec<&str> = backup.body.lines().collect();
    assert_eq!(lines[0], "### PART ###");
    let stamp: f64 = lines[1].strip_prefix("## ").unwrap().parse().unwrap();
    assert!((stamp - clock::now()).abs() < 5.0, "{}", lines[1]);
    assert_eq!(lines[2], "##WA.v8.7.19");
    assert_eq!(lines[3], "#board.name=LiteBeam 5AC (simulated)");
    let second = 1 + lines[1..]
        .iter()
        .position(|l| *l == "### PART ###")
        .unwrap();
    let head: Vec<&str> = lines[1..second - 1]
        .iter()
        .map(|l| l.strip_prefix('#').unwrap())
        .collect();
    let digest: String = Md5::digest(format!("{}\n", head.join("\n")).as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(lines[second - 1], format!("#{digest}"));
    assert!(backup.body.contains("\nusers.1.name=admin\n"));
    assert!(backup.body.contains("\nusers.1.password=$1$simulated$"));

    let sb = login(&b)?;
    let invalid = r#"{"code": 1, "message": "Invalid configuration file"}"#;
    let last_part_off = b"radio.status=enabled\n### PART ###\nradio.status=disabled\n";
    let reply = upload(&b, "/cfgupl.cgi", "cfgfile", last_part_off, &sb)?;
    assert_eq!(reply.body, invalid);
    assert_eq!(
        request(&b, "POST", "/cfgupl.cgi", "", Some(&sb))?.body,
        invalid
    );
    let reply = upload(&b, "/cfgupl.cgi", "cfgfile", &backup.bytes, &sb)?;
    assert_eq!(reply.body, r#"{"ok": true, "code": 0}"#);
    let config = request(&b, "GET", "/getcfg.cgi", "", Some(&sb))?;
    assert_eq!(config.header("X-Cfg-Modified"), Some("1"));
    assert!(config.body.contains("users.1.name=admin\n"));
    let applied = request(&b, "POST", "/apply.cgi", "", Some(&sb))?;
    assert_eq!(applied.body, r#"{"code": 0}"#);
    assert!(silent(&b));
    sleep(ms(800));
    let factory = request(&b, "POST", "/api/auth", "username=ubnt&password=ubnt", None)?;
    assert_eq!(factory.status, 403);
    let again = login_with(&b, "username=admin&password=Alpha-Pass-1")?;
    assert_eq!(status_of(&b, &again)?["host"]["hostname"], "AP-North-Tower");
    assert_eq!(
        shared_b.device().events,
        ["backup-uploaded", "backup-applied"]
    );
    Ok(())
}

/// Matrix row E01-REQ-32.13 runs this one inside `unshare -rn` with only `lo` up.
#[test]
fn update_check_download_and_notes_are_answered_locally() -> R<()> {
    let mut m = make("127.0.0.172");
    m.fw_update = Some("WA.v8.7.20");
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let notes = request(&at, "GET", "/changelog.md", "", None)?;
    assert_eq!(
        (notes.status, notes.body.as_str()),
        (200, "# airOS v8.7.20 (simulated)\n\n- Fixes.\n")
    );
    assert_eq!(notes.header("Content-Type"), Some("text/markdown"));
    let session = login(&at)?;
    let check = request(
        &at,
        "POST",
        "/api/fw/update-check",
        "force=yes",
        Some(&session),
    )?;
    let offer = json!({"date": "20261001", "version": "WA.v8.7.20", "update": true,
                       "security": "", "changelog": format!("http://{at}/changelog.md")});
    assert_eq!(check.body, dumps(&offer));
    let eula = request(&at, "POST", "/api/fw/download-eula", "", Some(&session))?;
    assert_eq!(
        (eula.body.as_str(), eula.header("Content-Type")),
        (
            "<h1>License</h1><p>Simulated license.</p>",
            Some("text/html")
        )
    );
    let progress = request(&at, "POST", "/api/fw/download-progress", "", Some(&session))?;
    assert_eq!(progress.body, r#"{"progress": 100}"#);
    let download = request(&at, "POST", "/api/fw/download", "", Some(&session))?;
    assert_eq!(download.body, r#"{"ok": true}"#);
    let warnings = request(&at, "GET", "/api/warnings", "", Some(&session))?.json()?;
    assert_eq!(
        dumps(&warnings["firmware"]),
        r#"{"isThirdParty": false, "requirePasswd": false, "version": "WA.v8.7.20", "uploaded": true}"#
    );
    assert_eq!(shared.device().events, ["fw-check-forced", "fw-downloaded"]);

    let mut m = make("127.0.0.173");
    m.fw_update = Some("offline");
    let (_, offline) = start(m)?;
    let offline = offline.to_string();
    let session = login(&offline)?;
    let check = request(&offline, "POST", "/api/fw/update-check", "", Some(&session))?;
    assert_eq!(
        check.body,
        r#"{"status": 0, "error": "connection failed", "error_details": "host or service not provided, or not known"}"#
    );

    let (shared, none) = start(make("127.0.0.174"))?;
    let none = none.to_string();
    let session = login(&none)?;
    let check = request(&none, "POST", "/api/fw/update-check", "", Some(&session))?;
    assert_eq!(check.body, r#"{"update": false}"#);
    let notes = request(&none, "GET", "/changelog.md", "", None)?;
    assert_eq!(notes.body, "# airOS v8.7.20 (simulated)\n\n- Fixes.\n");
    let download = request(&none, "POST", "/api/fw/download", "", Some(&session))?;
    assert_eq!(download.body, r#"{"ok": true}"#);
    let flash = request(&none, "POST", "/fwflash.cgi", "do_update=1", Some(&session))?;
    assert_eq!(
        flash.body,
        r#"{"code": 1, "message": "No firmware to update"}"#
    );
    assert_eq!(shared.device().events, ["fw-check", "fw-downloaded"]);
    Ok(())
}

#[test]
fn a_download_releases_the_lock_while_it_lasts() -> R<()> {
    let mut m = make("127.0.0.175");
    m.fw_update = Some("WA.v8.7.20");
    let (shared, address) = start(m)?;
    let at = address.to_string();
    shared.device().fw_download_seconds = 1.5;
    let session = login(&at)?;
    let (at2, sid, csrf) = (at.clone(), session.0.clone(), session.1.clone());
    let download = spawn(move || {
        let session = Session(sid, csrf);
        request(&at2, "POST", "/api/fw/download", "", Some(&session))
    });
    sleep(ms(500));
    let progress = request(&at, "POST", "/api/fw/download-progress", "", Some(&session))?;
    let done = progress.json()?["progress"].as_i64().unwrap();
    assert!((1..=99).contains(&done), "{}", progress.body);
    assert_eq!(status_of(&at, &session)?["host"]["fwversion"], "v8.7.19");
    let downloaded = download.join().unwrap()?;
    assert_eq!(downloaded.body, r#"{"ok": true}"#);
    let progress = request(&at, "POST", "/api/fw/download-progress", "", Some(&session))?;
    assert_eq!(progress.body, r#"{"progress": 100}"#);
    let dev = shared.device();
    assert_eq!(dev.fw_pending.as_deref(), Some("WA.v8.7.20"));
    assert_eq!(dev.events, ["fw-download-progress", "fw-downloaded"]);
    Ok(())
}

/// A simulated firmware: `UBNT`, then the version near the start.
fn firmware(version: &[u8], third_party: bool) -> Vec<u8> {
    let mut data = b"UBNT".to_vec();
    data.extend([0; 12]);
    data.extend(version);
    data.push(0);
    if third_party {
        data.extend(b"third-party\0");
    }
    data.extend((0..4096_u32).map(|i| (i * 7 % 251) as u8));
    data
}

#[test]
fn a_firmware_is_checked_flashed_and_runs_after_its_reboot() -> R<()> {
    let mut m = make("127.0.0.176");
    m.restart = 0.5;
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let session = login(&at)?;
    let none = r#"{"code": 1, "message": "No firmware to update"}"#;
    let flash = request(&at, "POST", "/fwflash.cgi", "do_update=1", Some(&session))?;
    assert_eq!(flash.body, none);
    let invalid = r#"{"code": 1, "err": 101, "message": "Invalid firmware file"}"#;
    let wrong = r#"{"code": 1, "err": 68, "message": "Wrong firmware architecture"}"#;
    for (data, answer) in [
        (&b"XXXX\0WA.v8.7.20\0"[..], invalid),
        (&b"UBNT\0\0\0\0firmware"[..], invalid),
        (&b"UBNT\0XC.v8.7.20\0"[..], wrong),
        (&b"UBNTWA.v8.7.20\0"[..], wrong), // (the leftmost word: UBNTWA)
    ] {
        let reply = upload(&at, "/fwupl.cgi", "fwfile", data, &session)?;
        assert_eq!(reply.body, answer);
    }
    let reply = request(&at, "POST", "/fwupl.cgi", "", Some(&session))?;
    assert_eq!(reply.body, invalid);
    let reply = upload(
        &at,
        "/fwupl.cgi",
        "fwfile",
        &firmware(b"WA.v8.7.20", true),
        &session,
    )?;
    assert_eq!(
        reply.body,
        r#"{"code": 0, "version": "WA.v8.7.20", "thirdParty": true}"#
    );
    let discard = request(&at, "POST", "/fwflash.cgi", "discard=1", Some(&session))?;
    assert_eq!(discard.body, r#"{"code": 0}"#);
    let warnings = request(&at, "GET", "/api/warnings", "", Some(&session))?.json()?;
    assert_eq!(warnings["firmware"]["uploaded"], false);
    let fw = firmware(b"WA.v8.7.20", false);
    let reply = upload(&at, "/fwupl.cgi", "fwfile", &fw, &session)?;
    assert_eq!(
        reply.body,
        r#"{"code": 0, "version": "WA.v8.7.20", "thirdParty": false}"#
    );
    let flash = request(&at, "POST", "/fwflash.cgi", "do_update=1", Some(&session))?;
    assert_eq!(flash.body, r#"{"code": 0}"#);
    // no answer for restart × 3, then the new firmware, and the sessions gone
    sleep(ms(600));
    assert!(silent(&at));
    sleep(ms(1100));
    let old = request(&at, "GET", "/status.cgi", "", Some(&session))?;
    assert_eq!(old.status, 403);
    let session = login(&at)?;
    assert_eq!(status_of(&at, &session)?["host"]["fwversion"], "v8.7.20");
    let events = shared.device().events.clone();
    assert_eq!(
        events,
        ["fw-uploaded", "fw-discarded", "fw-uploaded", "fw-flashed"]
    );
    Ok(())
}

#[test]
fn with_a_flash_delay_the_web_answers_until_the_timer_flashes() -> R<()> {
    let mut m = make("127.0.0.177");
    m.restart = 0.5;
    let (shared, address) = start(m)?;
    let at = address.to_string();
    shared.device().flash_delay = 0.5;
    let session = login(&at)?;
    upload(
        &at,
        "/fwupl.cgi",
        "fwfile",
        &firmware(b"WA.v8.7.20", false),
        &session,
    )?;
    let flash = request(&at, "POST", "/fwflash.cgi", "do_update=1", Some(&session))?;
    assert_eq!(flash.body, r#"{"code": 0}"#);
    assert_eq!(status_of(&at, &session)?["host"]["fwversion"], "v8.7.19");
    sleep(ms(900));
    assert!(silent(&at));
    sleep(ms(1500));
    let session = login(&at)?;
    assert_eq!(status_of(&at, &session)?["host"]["fwversion"], "v8.7.20");
    // the timer with no firmware left (discarded meanwhile) changes nothing
    upload(
        &at,
        "/fwupl.cgi",
        "fwfile",
        &firmware(b"WA.v8.7.21", false),
        &session,
    )?;
    request(&at, "POST", "/fwflash.cgi", "do_update=1", Some(&session))?;
    request(&at, "POST", "/fwflash.cgi", "discard=1", Some(&session))?;
    sleep(ms(800));
    assert_eq!(status_of(&at, &session)?["host"]["fwversion"], "v8.7.20");
    let events = shared.device().events.clone();
    assert_eq!(
        events,
        ["fw-uploaded", "fw-flashed", "fw-uploaded", "fw-discarded"]
    );
    Ok(())
}

/// `/api/auth`'s answer to a setup's form: `{"error": …}`.
fn setup_error(at: &str, form: &str) -> R<String> {
    let reply = request(at, "POST", "/api/auth", form, None)?;
    assert_eq!(reply.status, 200, "{form}: {}", reply.body);
    Ok(reply.body)
}

fn error(text: &str) -> String {
    dumps(&json!({ "error": text }))
}

fn countries() -> Value {
    json!([{"code": 484, "name": "Mexico"}, {"code": 840, "name": "United States"},
           {"code": 724, "name": "Spain"}])
}

#[test]
fn the_first_setup_checks_its_form_in_the_pythons_order() -> R<()> {
    let mut m = make("127.0.0.178");
    m.restart = 1.0;
    m.first_setup = true;
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let info = request(&at, "GET", "/api/info/public", "", None)?;
    let waiting = json!({"ui_lang": "en_US", "product_name": "LiteBeam 5AC (simulated)",
                         "default_password": true,
                         "setup_data": {"rd_countries": countries(),
                                        "license_agreement": "(simulated terms of use)",
                                        "default_password": true}});
    assert_eq!(info.body, dumps(&waiting));
    let creds = "username=ubnt&password=ubnt";
    let backup = |text: &str| {
        format!(
            "device_setup=first&new_ccode=840&{creds}&new_config={}",
            quote(text)
        )
    };
    let structure = "radio.status=enabled\nradio.1.status=enabled\n";
    for (form, text) in [
        (
            "device_setup=first".to_owned(),
            "Missing device setup params.",
        ),
        (
            "device_setup=first&new_ccode=".to_owned(),
            "Missing device setup params.",
        ),
        (
            "device_setup=first&new_ccode=840&username=ubnt&password=x".to_owned(),
            "Invalid credentials",
        ),
        (
            "device_setup=first&new_ccode=840&password=ubnt".to_owned(),
            "Invalid credentials",
        ),
        (
            format!("device_setup=cfg&{creds}"),
            "Please provide backup config for device setup.",
        ),
        (
            format!("device_setup=first&new_ccode=999&{creds}"),
            "Invalid country code",
        ),
        (
            format!("device_setup=first&new_ccode=MX&{creds}"),
            "Invalid country code",
        ),
        (
            format!("device_setup=first&new_ccode=99999999999999999999484&{creds}"),
            "Invalid country code",
        ),
        (
            backup("radio.status=enabled\n"),
            "Invalid configuration file structure",
        ),
        (
            backup(structure),
            "Error reading firmware version from uploaded config.",
        ),
        (
            backup(&format!("##XW.v6.3.16\n{structure}")),
            "Uploaded configuration file is not compatible with current firmware version",
        ),
        (
            format!("device_setup=first&new_ccode=840&{creds}"),
            "Please provide username and password for user setup.",
        ),
        (
            format!("device_setup=first&new_ccode=840&{creds}&new_username=Operator"),
            "Please provide username and password for user setup.",
        ),
    ] {
        assert_eq!(setup_error(&at, &form)?, error(text), "{form}");
    }
    assert!(shared.device().events.is_empty());
    let form = format!(
        "device_setup=first&new_ccode=%20840&new_lang=es_ES&{creds}&new_username=Operator\
         &new_password=Secure-Key-2026x"
    );
    let setup = request(&at, "POST", "/api/auth", &form, None)?;
    assert_eq!(setup.status, 200, "{}", setup.body);
    assert_eq!(setup.json()?["ccode"], 840);
    assert!(setup.header("Set-Cookie").is_some());
    assert!(silent(&at));
    sleep(ms(700));
    let session = login_with(&at, "username=Operator&password=Secure-Key-2026x")?;
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?.body;
    for line in [
        "radio.countrycode=840\n",
        "radio.1.countrycode=840\n",
        "gui.language=es_ES\n",
        "users.1.name=Operator\n",
    ] {
        assert!(config.contains(line), "{line}");
    }
    let info = request(&at, "GET", "/api/info/public", "", None)?;
    let done = json!({"ui_lang": "es_ES", "product_name": "LiteBeam 5AC (simulated)",
                      "setup_complete": true});
    assert_eq!(info.body, dumps(&done));
    for (form, text) in [
        (
            "device_setup=first&new_ccode=840",
            "Device setup is already complete.",
        ),
        (
            "device_setup=cfg",
            "Cannot upload backup config because device is already setup.",
        ),
        (
            "device_setup=user",
            "Cannot create new username & password because they are already setup.",
        ),
    ] {
        assert_eq!(setup_error(&at, form)?, error(text), "{form}");
    }
    assert_eq!(shared.device().events, ["country", "first-setup"]);
    Ok(())
}

#[test]
fn a_first_setup_from_a_backup_waits_to_be_applied_or_discarded() -> R<()> {
    let mut donor = make("127.0.0.179");
    donor.user = "keeper";
    donor.password = "Keeper-Pass-9";
    let (_, donor) = start(donor)?;
    let donor = donor.to_string();
    let sd = login_with(&donor, "username=keeper&password=Keeper-Pass-9")?;
    let backup = request(&donor, "GET", "/cfg.cgi", "", Some(&sd))?.body;
    let mut m = make("127.0.0.180");
    m.restart = 0.6;
    m.first_setup = true;
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let form = format!(
        "device_setup=first&new_ccode=724&new_lang=fr_FR&username=ubnt&password=ubnt\
         &new_config={}",
        quote(&backup)
    );
    let session = login_with(&at, &form)?;
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?;
    assert_eq!(config.header("X-Cfg-Modified"), Some("1"));
    for line in [
        "radio.countrycode=724\n",
        "gui.language=fr_FR\n",
        "users.1.name=keeper\n",
    ] {
        assert!(config.body.contains(line), "{line}");
    }
    let info = request(&at, "GET", "/api/info/public", "", None)?.json()?;
    assert_eq!(info["setup_complete"], true);
    let discard = request(&at, "POST", "/discard.cgi", "", Some(&session))?;
    assert_eq!(
        discard.body,
        r#"{"ok": true, "fast_restart": true, "code": 0}"#
    );
    let info = request(&at, "GET", "/api/info/public", "", None)?.json()?;
    assert_eq!(info["default_password"], true);
    assert_eq!(info["setup_data"]["default_password"], true);
    let session = login_with(&at, &form)?;
    let applied = request(&at, "POST", "/apply.cgi", "", Some(&session))?;
    assert_eq!(applied.body, r#"{"code": 0}"#);
    assert!(silent(&at));
    sleep(ms(800));
    let factory = request(
        &at,
        "POST",
        "/api/auth",
        "username=ubnt&password=ubnt",
        None,
    )?;
    assert_eq!(factory.status, 403);
    let session = login_with(&at, "username=keeper&password=Keeper-Pass-9")?;
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?;
    assert_eq!(config.header("X-Cfg-Modified"), Some("0"));
    assert!(config.body.contains("radio.countrycode=724\n"));
    assert_eq!(
        shared.device().events,
        [
            "first-setup-backup",
            "backup-discarded",
            "first-setup-backup",
            "backup-applied"
        ]
    );
    Ok(())
}

#[test]
fn a_factory_password_device_takes_a_backup_as_its_setup() -> R<()> {
    // the backup: another simulator's, sent with `device_setup=cfg` as airos-tui sends it to a
    // device with the factory password (airos_tui/cli.py:250-253)
    let mut donor = make("127.0.0.187");
    donor.user = "owner";
    donor.password = "Owner-Pass-7";
    let (_, donor) = start(donor)?;
    let donor = donor.to_string();
    let sd = login_with(&donor, "username=owner&password=Owner-Pass-7")?;
    let backup = request(&donor, "GET", "/cfg.cgi", "", Some(&sd))?.body;
    let mut m = make("127.0.0.188");
    m.restart = 0.6;
    m.factory_password = true;
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let creds = "username=ubnt&password=ubnt";
    // the Python's answer to a setup taken: a login's, with its session
    let login_answer = request(&at, "POST", "/api/auth", creds, None)?;
    assert_eq!(login_answer.status, 200);
    let form = format!("device_setup=cfg&{creds}&new_config={}", quote(&backup));
    let setup = |at: &str| -> R<()> {
        let reply = request(at, "POST", "/api/auth", &form, None)?;
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, login_answer.body.as_str())
        );
        assert!(
            reply
                .header("Set-Cookie")
                .is_some_and(|c| c.starts_with("AIROS_"))
        );
        assert!(reply.header("X-CSRF-ID").is_some());
        Ok(())
    };
    let name = "\"ui_lang\": \"en_US\", \"product_name\": \"LiteBeam 5AC (simulated)\"";
    let info =
        |at: &str| -> R<String> { Ok(request(at, "GET", "/api/info/public", "", None)?.body) };
    let factory = format!("{{{name}, \"setup_complete\": true, \"default_password\": true}}");
    let done = format!("{{{name}, \"setup_complete\": true}}");
    assert_eq!(info(&at)?, factory);

    setup(&at)?;
    {
        let dev = shared.device();
        assert!(dev.backup_loaded);
        assert_eq!(dev.setup_before_backup, Some((false, true)));
        assert!(!dev.setup_pending && !dev.factory_password);
    }
    assert_eq!(info(&at)?, done);
    let session = login(&at)?; // (the factory ones, until the backup is applied)
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?;
    assert_eq!(config.header("X-Cfg-Modified"), Some("1"));
    assert!(config.body.contains("users.1.name=owner\n"));
    // discarded: the factory password again
    let discard = request(&at, "POST", "/discard.cgi", "", Some(&session))?;
    assert_eq!(
        discard.body,
        r#"{"ok": true, "fast_restart": true, "code": 0}"#
    );
    {
        let dev = shared.device();
        assert!(!dev.backup_loaded);
        assert_eq!(dev.setup_before_backup, None);
        assert!(!dev.setup_pending && dev.factory_password);
    }
    assert_eq!(info(&at)?, factory);

    // taken again, and applied: the backup's administrator logs in
    setup(&at)?;
    let applied = request(&at, "POST", "/apply.cgi", "", Some(&session))?;
    assert_eq!(applied.body, r#"{"code": 0}"#);
    assert!(silent(&at));
    sleep(ms(800));
    {
        let dev = shared.device();
        assert!(!dev.backup_loaded);
        assert_eq!(dev.setup_before_backup, None);
        assert!(!dev.setup_pending && !dev.factory_password);
    }
    assert_eq!(info(&at)?, done);
    assert_eq!(request(&at, "POST", "/api/auth", creds, None)?.status, 403);
    login_with(&at, "username=owner&password=Owner-Pass-7")?;
    assert_eq!(
        shared.device().events,
        [
            "first-setup-backup",
            "backup-discarded",
            "first-setup-backup",
            "backup-applied"
        ]
    );
    Ok(())
}

/// `airos-tui-simulator --bind BIND --port PORT --restart 0.3 FLAGS` through `cli::run`, on a
/// thread of its own (it serves until the process ends); its address once it answers.
fn command_line(bind: &str, flags: &[&str]) -> R<String> {
    let port = PORT.to_string();
    let mut args: Vec<String> = ["--bind", bind, "--port", &port, "--restart", "0.3"]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    args.extend(flags.iter().map(|f| (*f).to_owned()));
    spawn(move || {
        let env = |name: &str| (name == "AIROS_LANG").then(|| "en".to_owned());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        airos_tui_sim::cli::run("airos-tui-simulator", &args, &env, &mut out, &mut err)
    });
    let at = format!("{bind}:{PORT}");
    for _ in 0..200 {
        if request(&at, "GET", "/", "", None).is_ok_and(|r| r.status == 200) {
            return Ok(at);
        }
        sleep(ms(25));
    }
    Err(format!("no simulator answers at {at}"))
}

#[test]
fn the_setup_and_emergency_flags_through_the_command_line() -> R<()> {
    let name = "\"ui_lang\": \"en_US\", \"product_name\": \"LiteBeam 5AC (simulated)\"";
    let warnings = |code: i64| {
        format!(
            "{{\"isDefaultPasswd\": true, \"customScripts\": false, \"isWatchdogReset\": 0, \
             \"label\": 0, \"chAvailable\": false, \"emergReasonCode\": {code}, \"firmware\": \
             {{\"isThirdParty\": false, \"requirePasswd\": false, \"version\": \"\", \
             \"uploaded\": false}}}}"
        )
    };
    for (bind, flags, info, code) in [
        (
            "127.0.0.189",
            &["--factory-password"][..],
            format!("{{{name}, \"setup_complete\": true, \"default_password\": true}}"),
            -1,
        ),
        (
            "127.0.0.190",
            &["--no-setup-wizard"][..],
            format!("{{{name}}}"),
            -1,
        ),
        (
            "127.0.0.191",
            &["--emergency", "0"][..],
            format!("{{{name}, \"setup_complete\": true}}"),
            0,
        ),
    ] {
        let at = command_line(bind, flags)?;
        let reply = request(&at, "GET", "/api/info/public", "", None)?;
        assert_eq!(reply.body, info, "{flags:?}");
        let session = login(&at)?;
        let reply = request(&at, "GET", "/api/warnings", "", Some(&session))?;
        assert_eq!(reply.body, warnings(code), "{flags:?}");
    }
    Ok(())
}

#[test]
fn the_setup_flags_and_the_emergency_notice_as_make_server_sets_them() -> R<()> {
    let name = "\"ui_lang\": \"en_US\", \"product_name\": \"LiteBeam 5AC (simulated)\"";
    // --factory-password: set up, its web asks for a new administrator
    let mut m = make("127.0.0.181");
    m.restart = 0.3;
    m.factory_password = true;
    let (_, address) = start(m)?;
    let at = address.to_string();
    let info = request(&at, "GET", "/api/info/public", "", None)?;
    assert_eq!(
        info.body,
        format!("{{{name}, \"setup_complete\": true, \"default_password\": true}}")
    );
    login(&at)?;
    let creds = "username=ubnt&password=ubnt";
    let first = format!("device_setup=first&new_ccode=840&{creds}");
    assert_eq!(
        setup_error(&at, &first)?,
        error("Device setup is already complete.")
    );
    let form = format!("device_setup=user&{creds}&new_username=Boss&new_password=Boss-Pass-1");
    login_with(&at, &form)?;
    sleep(ms(300));
    login_with(&at, "username=Boss&password=Boss-Pass-1")?;
    let info = request(&at, "GET", "/api/info/public", "", None)?;
    assert_eq!(info.body, format!("{{{name}, \"setup_complete\": true}}"));

    // --no-setup-wizard: no setup, and none after a reset
    let mut m = make("127.0.0.182");
    m.restart = 0.3;
    m.setup_wizard = false;
    let (_, address) = start(m)?;
    let at = address.to_string();
    let plain = format!("{{{name}}}");
    assert_eq!(
        request(&at, "GET", "/api/info/public", "", None)?.body,
        plain
    );
    let refused = request(&at, "POST", "/api/auth", &first, None)?;
    assert_eq!(
        (refused.status, refused.body.as_str()),
        (403, r#"{"error": "Invalid credentials"}"#)
    );
    let session = login(&at)?;
    let reset = request(&at, "POST", "/reset.cgi", "reset=yes", Some(&session))?;
    assert_eq!(reset.body, r#"{"ok": true}"#);
    sleep(ms(800));
    assert_eq!(
        request(&at, "GET", "/api/info/public", "", None)?.body,
        plain
    );
    login(&at)?;

    // --first-setup with --factory-password: waiting for its first setup
    let mut m = make("127.0.0.183");
    m.first_setup = true;
    m.factory_password = true;
    let (shared, _) = start(m)?;
    let dev = shared.device();
    assert!(dev.wizard && dev.setup_pending && !dev.factory_password);
    drop(dev);

    // --emergency 0: the ping watchdog's notice, kept across a reboot until dismissed
    let mut m = make("127.0.0.184");
    m.restart = 0.3;
    m.emergency = 0;
    let (_, address) = start(m)?;
    let at = address.to_string();
    let session = login(&at)?;
    let warnings = request(&at, "GET", "/api/warnings", "", Some(&session))?;
    assert_eq!(
        warnings.body,
        "{\"isDefaultPasswd\": true, \"customScripts\": false, \"isWatchdogReset\": 0, \
         \"label\": 0, \"chAvailable\": false, \"emergReasonCode\": 0, \"firmware\": \
         {\"isThirdParty\": false, \"requirePasswd\": false, \"version\": \"\", \"uploaded\": \
         false}}"
    );
    request(&at, "POST", "/reboot.cgi", "reboot=yes", Some(&session))?;
    sleep(ms(800));
    let session = login(&at)?;
    let warnings = request(&at, "GET", "/api/warnings", "", Some(&session))?.json()?;
    assert_eq!(warnings["emergReasonCode"], 0);
    let get = request(&at, "GET", "/api/warnings/dismiss", "", Some(&session))?;
    assert_eq!(get.status, 404);
    let dismiss = request(&at, "POST", "/api/warnings/dismiss", "", Some(&session))?;
    assert_eq!(dismiss.body, r#"{"ok": true}"#);
    let warnings = request(&at, "GET", "/api/warnings", "", Some(&session))?.json()?;
    assert_eq!(warnings["emergReasonCode"], -1);
    Ok(())
}

#[test]
fn passwords_the_management_radio_and_the_factory_reset() -> R<()> {
    let mut m = make("127.0.0.185");
    m.restart = 1.0;
    m.password = "Start-Pass-1";
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let session = login_with(&at, "username=ubnt&password=Start-Pass-1")?;
    let pwd = |form: &str| -> R<String> {
        Ok(request(&at, "POST", "/pwd.cgi", form, Some(&session))?.body)
    };
    let (yes, no) = (r#"{"success": true}"#, r#"{"success": false}"#);
    // the read-only account: no current password asked, and the account turned on
    assert_eq!(pwd("change=yes&ro=1&pwd=Read-Only-1")?, yes);
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?.body;
    assert!(config.contains("users.2.status=enabled\nusers.2.uid=100\n"));
    assert!(config.contains("users.2.password=-\n"));
    assert_eq!(pwd("change=yes&ro=1&pwd=")?, no);
    assert_eq!(pwd("change=yes&ro=0&oldPwd=wrong&pwd=x")?, no);
    assert_eq!(pwd("change=no&ro=0&oldPwd=Start-Pass-1&pwd=x")?, no);
    assert_eq!(
        pwd("change=yes&ro=0&oldPwd=Start-Pass-1&pwd=New-Pass-2")?,
        yes
    );
    let old = request(
        &at,
        "POST",
        "/api/auth",
        "username=ubnt&password=Start-Pass-1",
        None,
    )?;
    assert_eq!(old.status, 403);
    login_with(&at, "username=ubnt&password=New-Pass-2")?;
    // an empty new password is taken
    assert_eq!(pwd("change=yes&ro=0&oldPwd=New-Pass-2&pwd=")?, yes);
    login_with(&at, "username=ubnt&password=")?;

    // the management radio: on for 15 minutes, its web restarting a moment
    let provmode = |form: &str| request(&at, "POST", "/api/provmode", form, Some(&session));
    assert_eq!(provmode("action=on")?.status, 404);
    assert_eq!(provmode("action=start")?.body, r#"{"ok": true}"#);
    assert!(silent(&at));
    sleep(ms(700));
    let status = status_of(&at, &session)?;
    assert_eq!(status["provmode"]["status"], 2);
    let left = status["provmode"]["timeout"].as_i64().unwrap();
    assert!((890..=900).contains(&left), "{left}");
    assert_eq!(status["services"]["airview"], 3);
    assert_eq!(provmode("action=stop")?.body, r#"{"ok": true}"#);
    sleep(ms(700));
    let status = status_of(&at, &session)?;
    assert_eq!(status["provmode"], json!({}));
    assert_eq!(status["services"]["airview"], 2);

    // the factory reset: its first configuration, the sessions gone, its first setup waiting
    let reset = request(&at, "POST", "/reset.cgi", "reset=no", Some(&session))?;
    assert_eq!(reset.status, 404);
    let reset = request(&at, "POST", "/reset.cgi", "reset=yes", Some(&session))?;
    assert_eq!(reset.body, r#"{"ok": true}"#);
    assert!(silent(&at));
    sleep(ms(2300));
    assert_eq!(
        request(&at, "GET", "/status.cgi", "", Some(&session))?.status,
        403
    );
    let session = login(&at)?;
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?.body;
    assert!(config.contains("users.2.status=disabled\n"));
    let info = request(&at, "GET", "/api/info/public", "", None)?.json()?;
    assert_eq!(info["default_password"], true);
    assert_eq!(info["setup_data"]["rd_countries"], countries());
    let warnings = request(&at, "GET", "/api/warnings", "", Some(&session))?.json()?;
    assert_eq!(warnings["isDefaultPasswd"], true);
    assert_eq!(
        shared.device().events,
        [
            "ro-password",
            "password",
            "password",
            "provmode-start",
            "provmode-stop",
            "reset"
        ]
    );
    Ok(())
}

/// A member of a tar: name, type, mode, mtime and data.
type Member = (String, u8, i64, i64, Vec<u8>);

/// The members of a tar, up to its end.
fn members(tar: &[u8]) -> R<Vec<Member>> {
    let field = |block: &[u8], from: usize, to: usize| {
        let text = String::from_utf8_lossy(&block[from..to]).into_owned();
        text.trim_end_matches('\0').to_owned()
    };
    let octal = |text: String| i64::from_str_radix(&text, 8).map_err(|e| format!("{text}: {e}"));
    let mut out = Vec::new();
    let mut at = 0;
    while at + 512 <= tar.len() && tar[at..at + 512].iter().any(|&b| b != 0) {
        let block = &tar[at..at + 512];
        let size = usize::try_from(octal(field(block, 124, 136))?).map_err(|e| e.to_string())?;
        let data = tar.get(at + 512..at + 512 + size).ok_or("a short member")?;
        out.push((
            field(block, 0, 100),
            block[156],
            octal(field(block, 100, 108))?,
            octal(field(block, 136, 148))?,
            data.to_vec(),
        ));
        at += 512 + size.div_ceil(512) * 512;
    }
    Ok(out)
}

/// Python's `tarfile` writing the same members (an uncompressed `"w"`, the same `TarFile`).
const TARFILE: &str = r#"
import io, json, tarfile
buf = io.BytesIO()
with tarfile.open(fileobj=buf, mode="w") as tar:
    for name, text, mtime in json.load(sys.stdin):
        info = tarfile.TarInfo(name)
        if text is None:
            info.type, info.mode, info.mtime = tarfile.DIRTYPE, 0o755, mtime
            tar.addfile(info)
        else:
            data = text.encode()
            info.size, info.mtime = len(data), mtime
            tar.addfile(info, io.BytesIO(data))
print(buf.getvalue().hex())
"#;

#[test]
fn the_support_file_is_the_tar_that_pythons_tarfile_writes() -> R<()> {
    let (_, address) = start(make("127.0.0.186"))?;
    let at = address.to_string();
    let session = login(&at)?;
    let reply = request(&at, "GET", "/support.cgi", "", Some(&session))?;
    assert_eq!(reply.status, 200);
    assert_eq!(
        reply.header("Content-Type"),
        Some("application/force-download")
    );
    assert_eq!(
        reply.header("Content-Disposition"),
        Some("attachment; filename=\"WA-68d79a98fbff.sup\"")
    );
    let gz = &reply.bytes;
    assert_eq!(&gz[..4], b"\x1f\x8b\x08\x00"); // deflate, no name
    let mtime = u32::from_le_bytes([gz[4], gz[5], gz[6], gz[7]]);
    assert!((f64::from(mtime) - clock::now()).abs() < 5.0);
    assert_eq!(&gz[8..10], &[0, 255]); // level 6, the system unknown
    let mut tar = Vec::new();
    flate2::read::GzDecoder::new(&gz[..])
        .read_to_end(&mut tar)
        .unwrap();
    assert_eq!(tar.len() % 10240, 0);
    let members = members(&tar)?;
    let folder = "support-WA-68d79a98fbff";
    let names: Vec<&str> = members.iter().map(|m| m.0.as_str()).collect();
    assert_eq!(
        names,
        [
            format!("{folder}/"),
            format!("{folder}/uptime"),
            format!("{folder}/status.cgi.txt"),
            format!("{folder}/system.cfg")
        ]
    );
    let kinds: Vec<(u8, i64)> = members.iter().map(|m| (m.1, m.2)).collect();
    assert_eq!(
        kinds,
        [(b'5', 0o755), (b'0', 0o644), (b'0', 0o644), (b'0', 0o644)]
    );
    let input: Vec<Value> = members
        .iter()
        .map(|(name, kind, _, mtime, data)| {
            let text = (*kind == b'0').then(|| String::from_utf8(data.clone()).unwrap());
            json!([name, text, mtime])
        })
        .collect();
    let theirs = python(TARFILE, &Value::Array(input).to_string())?;
    let ours: String = tar.iter().map(|b| format!("{b:02x}")).collect();
    assert!(ours == theirs.trim(), "the tars differ");
    // what each holds: the uptime, status.cgi as json.dumps(indent=1) writes it, the
    // configuration in use with its passwords masked
    let text = |i: usize| String::from_utf8(members[i].4.clone()).unwrap();
    let uptime: i64 = text(1).strip_suffix('\n').unwrap().parse().unwrap();
    assert!((0..10).contains(&uptime));
    let status = text(2);
    let redumped = python(
        "import json\nprint(json.dumps(json.loads(sys.stdin.read()), indent=1), end='')",
        &status,
    )?;
    assert_eq!(status, redumped);
    assert!(status.starts_with("{\n \"host\": {\n  \"hostname\": \"AP-North-Tower\",\n"));
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?.body;
    assert_eq!(text(3), config);
    assert!(config.contains("users.1.password=-\n"));
    Ok(())
}

/// xorshift64: the generated cases below, the same on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below as u64) as usize
    }
}

const BACKUPS: &str = r#"
import json
from airos_simulator.device import Device
for line in sys.stdin:
    t = json.loads(line)
    print(json.dumps([Device.setup_backup_problem(t), list(Device.backup_config(t).items())]))
"#;

const FIRMWARES: &str = r#"
import json
from airos_simulator.device import Device
d = Device(8, "ubnt", "ubnt", 8.0, 180)
for line in sys.stdin:
    print(json.dumps(d.check_firmware(bytes.fromhex(json.loads(line)))))
"#;

#[test]
fn the_backup_and_firmware_matchers_answer_as_the_pythons_regexes() -> R<()> {
    let config = "radio.status=enabled\nradio.1.status=disabled\n";
    let mut texts: Vec<String> = [
        "##WA.v8.7.19",
        "## WA.v8.7.19",
        "#\t\u{a0}XC.v8.7.25.x",
        "##.v8.7",
        "# .v8.7",
        "#.v8.7",
        "#\u{1f}.v8.7",
        "#\u{a0}.v8.7.1",
        "###\u{3000}.v1.2",
        "#WA.v8.",
        "#WA.v.8.7",
        "#WA.x8.7.19",
        "WA.v8.7.19",
        "# XW.v6.3.16",
        "#XC.v8\u{85}.7",
        "#XC.v8\u{1c}7.1",
        "#XC\u{2028}.v8.7",
        "x\n##WA.v8.7.19",
    ]
    .iter()
    .map(|fw| format!("### PART ###\n{fw}\n### PART ###\n{config}"))
    .collect();
    texts.extend(
        [
            "### PART ###\r\nradio.status=enabled\n",
            "### PART###\nradio.status=enabled\n",
            "### PAR###\nradio.status=enabled\n",
            "x### PART ###\nradio.status=enabled\n",
            "radio.status=enabled\n### PART ###",
            "### PART SHA512 ###\nk=1\n### PART ###\n### PART ###\nk=2",
            "",
        ]
        .map(String::from),
    );
    let pieces = [
        "### PART ###\n",
        "### PART SHA512 ###\n",
        "### PART ###\r\n",
        "###",
        "PART",
        "#",
        "##",
        "# ",
        "#\t",
        "#\u{1f}",
        "#\u{a0}",
        " ",
        ".",
        "v",
        "WA",
        "XC",
        "XW",
        "8",
        "7",
        ".v8.7.19",
        "WA.v8.7.19",
        "\n",
        "\r",
        "\x0b",
        "\x1c",
        "\u{85}",
        "\u{2028}",
        "radio.status=enabled\n",
        "radio.1.status=enabled\n",
        "radio.status=disabled\n",
        "radio.1.status=off\n",
        "x=1\n",
        "=",
    ];
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    for _ in 0..2000 {
        let n = 1 + rng.next(24);
        texts.push((0..n).map(|_| pieces[rng.next(pieces.len())]).collect());
    }
    let input: String = texts.iter().map(|t| format!("{}\n", json!(t))).collect();
    let output = python(BACKUPS, &input)?;
    assert_eq!(output.lines().count(), texts.len());
    for (text, line) in texts.iter().zip(output.lines()) {
        let items: Vec<Value> = Device::backup_config(text)
            .iter()
            .map(|(k, v)| json!([k, v]))
            .collect();
        let ours = json!([Device::setup_backup_problem(text), items]);
        assert_eq!(dumps(&ours), line, "{text:?}");
    }

    let mut datas: Vec<Vec<u8>> = [
        &b"UBNT\0WA.v8.7.20\0"[..],
        b"UBNTWA.v8.7.20",
        b"UBNT WA.v8.7.20-rc.1+x",
        b"UBNT WA.v8.7",
        b"UBNT WA.v8..7.20",
        b"UBNT aWA.v8.7.20",
        b"UBNT _WA.v8.7.20",
        b"UBNT -WA.v8.7.20",
        b"UBNT WA.V8.7.20",
        b"UBNT XC.v8.7.20 third-party",
        b"UBN WA.v8.7.20",
        b"",
    ]
    .iter()
    .map(|d| d.to_vec())
    .collect();
    let mut late = b"UBNT".to_vec();
    late.extend([b' '; 499]);
    late.extend(b"WA.v8.7.20third-party");
    datas.push(late);
    let bytes: [&[u8]; 18] = [
        b"UBNT",
        b"\0",
        b"WA",
        b"XC",
        b"W",
        b"A",
        b".",
        b"v",
        b"8",
        b"7",
        b"20",
        b"_",
        b"a",
        b"-",
        b"third-party",
        b" ",
        b"Z9",
        b"\xff",
    ];
    for _ in 0..2000 {
        let mut data = if rng.next(10) < 7 {
            b"UBNT".to_vec()
        } else {
            Vec::new()
        };
        if rng.next(10) == 0 {
            data.extend(vec![b'x'; 490 + rng.next(20)]);
        }
        for _ in 0..1 + rng.next(16) {
            data.extend(bytes[rng.next(bytes.len())]);
        }
        datas.push(data);
    }
    let hex = |d: &[u8]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let input: String = datas.iter().map(|d| format!("\"{}\"\n", hex(d))).collect();
    let output = python(FIRMWARES, &input)?;
    assert_eq!(output.lines().count(), datas.len());
    let mut dev = Device::new(&Setup {
        version: 8,
        user: "ubnt",
        password: "ubnt",
        restart: 8.0,
        test_secs: Int::Small(180),
        mode: "bridge",
        mgmt_ip: None,
        dhcp_ip: "127.0.0.77",
        station: false,
    })?;
    for (data, line) in datas.iter().zip(output.lines()) {
        let ours = dev.check_firmware(data);
        assert_eq!(dumps(&ours), line, "{}", String::from_utf8_lossy(data));
    }
    Ok(())
}

#[test]
fn fw_update_is_checked_as_cli_py_checks_it() {
    let env = |name: &str| (name == "AIROS_LANG").then(|| "en".to_owned());
    for (args, message) in [
        (
            ["--airos", "6", "--fw-update", "v8.7.20"].as_slice(),
            "airos-tui-simulator: error: --fw-update only applies to airOS 8\n",
        ),
        (
            ["--fw-update", "nonsense"].as_slice(),
            "airos-tui-simulator: error: --fw-update: \"nonsense\" is not a version such as \
             v8.7.20, nor \"offline\"\n",
        ),
    ] {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = airos_tui_sim::cli::run("airos-tui-simulator", &args, &env, &mut out, &mut err);
        assert_eq!(code, 2);
        let err = String::from_utf8(err).unwrap();
        assert!(err.starts_with("usage: airos-tui-simulator "), "{err}");
        assert!(err.ends_with(message), "{err}");
    }
}
