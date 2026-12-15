//! airOS 6's web (`web6.py`): the paths airos-tui uses, as the real 6.3 web answers them: a
//! session of its own for each client that comes without one, a hidden token in the forms, a page
//! per section.
//!
//! The order of checks is the Python's: the session (a new one answers 302 to `/cookiechecker`
//! but at `/login.cgi` and `/poll.cgi`), `/poll.cgi`, `/login.cgi`, whether it has logged in (else
//! 302 to `/login.cgi`), the pages, and 404 for any other path.

use airos_tui_sim_data::port::{country_options, regdomain_v6, tables};
use serde_json::{Value, json};

use crate::device::{Cfg, Device, Int, Session, board, cfg_text, parse_cfg};
use crate::http::{Answer, Body};
use crate::web8::{Request, Step, cookie_name};

/// `LOGIN_V6` up to its message, and after it.
const LOGIN: (&str, &str) = (
    "<html><head><title>Login</title><script>
var globals = { first_login : false, postback : false };
</script></head><body><form method=\"post\" action=\"/login.cgi\">
<input name=\"username\"><input name=\"password\" type=\"password\"></form>",
    "</body></html>",
);

/// `_v6(method, path)`.
pub fn handle(dev: &mut Device, req: &Request<'_>) -> Result<Step, String> {
    respond(dev, req).map(Step::Answer)
}

fn respond(dev: &mut Device, req: &Request<'_>) -> Result<Answer, String> {
    let known = match req.sid.and_then(|sid| Some((sid, dev.sessions.get(sid)?))) {
        Some((sid, Session::V6 { auth, token })) if !sid.is_empty() => {
            Some((sid.to_owned(), *auth, token.clone()))
        }
        _ => None,
    };
    let mut cookie = None;
    let (sid, auth, token) = match known {
        Some(session) => session,
        None => {
            // the id first, then the token (C5's order)
            let sid = dev.token()?;
            let token = dev.token()?;
            let session = Session::V6 {
                auth: false,
                token: token.clone(),
            };
            dev.sessions.insert(sid.clone(), session);
            let set = format!("{}={sid}; Path=/", cookie_name());
            if !matches!(req.path, "/login.cgi" | "/poll.cgi") {
                return Ok(html(302, "")
                    .header("Set-Cookie", &set)
                    .header("Location", &format!("/cookiechecker?uri={}", req.path)));
            }
            cookie = Some(set);
            (sid, false, token)
        }
    };
    let with_cookie = |answer: Answer| match &cookie {
        Some(set) => answer.header("Set-Cookie", set),
        None => answer,
    };
    if req.path == "/poll.cgi" {
        return Ok(with_cookie(html(200, "")));
    }
    if req.path == "/login.cgi" {
        if req.method == "POST" {
            return Ok(login(dev, req, &sid));
        }
        return Ok(with_cookie(login_page("")));
    }
    if !auth {
        let location = format!("/login.cgi?uri={}", req.path);
        return Ok(html(302, "").header("Location", &location));
    }
    // What changes something acts, as 6.3's, only on a POST with the session's token (its web's
    // buttons): a GET, or no token, does nothing.
    let posted = req.method == "POST" && req.form("token") == Some(token.as_str());
    Ok(match req.path {
        "/" | "/index.cgi" => html(200, "<html>airOS 6 (simulated)</html>"),
        "/status.cgi" => Answer::new(200, Body::Json(dev.status()?)),
        "/cfg.cgi" => html(200, cfg_text(&dev.system)?).ctype("application/force-download"),
        "/getboardinfo.sh" => {
            let lines: String = board(6).iter().map(|(k, v)| format!("{k}={v}\n")).collect();
            html(200, lines).ctype("text/plain")
        }
        "/regdomain_by_country.cgi" => regdomain_by_country(dev, req)?,
        "/cc_change.cgi" => html(
            200,
            format!(
                "<select name=\"country_select\" id=\"country_select\"><option value=\"0\">Select \
                 New Country</option>{}</select>",
                country_options()?
            ),
        ),
        "/system.cgi" => {
            let error = if posted { upload(dev, req) } else { "" };
            html(200, system_page(dev, &token, error))
        }
        "/apply.cgi" => {
            if posted {
                apply(dev, req)?;
            }
            html(200, "")
        }
        "/discard.cgi" => {
            if posted {
                discard(dev, req)?;
            }
            html(200, "OK")
        }
        "/reboot.cgi" => {
            if posted {
                dev.reboot()?;
                return Ok(html(200, "<html>Rebooting...</html>"));
            }
            let form = format!(
                "<form method=\"POST\"><input type=\"hidden\" name=\"token\" value=\"{token}\" \
                 /></form>"
            );
            html(200, form)
        }
        "/pppinfo.cgi" => {
            if posted && req.form("action") == Some("restartppp") {
                dev.pppoe_restart();
            }
            html(200, pppinfo_page(dev, &token)?)
        }
        _ => html(404, "not found"),
    })
}

/// `_send(status, text)`.
fn html(status: u16, text: impl Into<String>) -> Answer {
    Answer::new(status, Body::Text(text.into()))
}

/// `LOGIN_V6 % message`.
fn login_page(message: &str) -> Answer {
    html(200, format!("{}{message}{}", LOGIN.0, LOGIN.1))
}

/// `POST /login.cgi`: the user and password it started with (a field missing from the form
/// equals an unknown password); then to the form's `uri`. It never sets the cookie, not even a
/// new session's.
fn login(dev: &mut Device, req: &Request<'_>, sid: &str) -> Answer {
    let user = req.form("username") == Some(dev.user.as_str());
    if !user || req.form("password") != dev.password.as_deref() {
        return login_page("<div>Invalid credentials.</div>");
    }
    if let Some(Session::V6 { auth, .. }) = dev.sessions.get_mut(sid) {
        *auth = true;
    }
    let uri = req.form("uri").filter(|uri| !uri.is_empty());
    html(302, "").header("Location", uri.unwrap_or("/index.cgi"))
}

/// The channels of a country (`country`, else the one it has, else 484's) with a width
/// (`chanbw`, else 20).
fn regdomain_by_country(dev: &Device, req: &Request<'_>) -> Result<Answer, String> {
    let given = |value: Option<&'_ str>| value.filter(|v| !v.is_empty()).map(str::to_owned);
    let bw = given(req.query("chanbw")).unwrap_or_else(|| "20".to_owned());
    let bw = match Int::parse(&bw)? {
        Int::Small(bw) => bw,
        Int::Big(_) => i64::MAX, // (as wide as no channel)
    };
    let cc = given(req.query("country"))
        .or_else(|| given(dev.running.get("radio.countrycode").map(String::as_str)))
        .unwrap_or_else(|| "484".to_owned());
    let lines = regdomain_v6(bw, tables::cc(&json!(cc))?)?;
    Ok(Answer::new(200, Body::Json(json!(lines))))
}

/// `/system.cgi`'s upload of a configuration, which waits to be applied; or its error.
fn upload(dev: &mut Device, req: &Request<'_>) -> &'static str {
    let wanted = req.form("cfgupload").is_some_and(|v| !v.is_empty());
    let Some(data) = req.uploaded("cfgfile").filter(|_| wanted) else {
        return "";
    };
    let new: Cfg = parse_cfg(&String::from_utf8_lossy(data));
    let on = |key: &str| new.get(key).is_some_and(|v| v == "enabled");
    if !on("radio.status") || !on("radio.1.status") {
        return "Invalid configuration file structure";
    }
    dev.system = new;
    dev.modified = true;
    ""
}

/// Whether a test mode is on (`if dev.test_until`).
fn testing(dev: &Device) -> bool {
    dev.test_until.is_some_and(|until| until != 0.0)
}

/// `/apply.cgi`: the uploaded configuration in test mode (`testmode`); or the test confirmed; or
/// it is used, if it is another one, and saved.
fn apply(dev: &mut Device, req: &Request<'_>) -> Result<(), String> {
    let event = if req.form("testmode").is_some_and(|v| !v.is_empty()) {
        dev.test_until = Some(dev.test_deadline()?);
        dev.apply_running(dev.system.clone())?;
        "test-start"
    } else if testing(dev) {
        dev.saved = dev.running.clone();
        dev.test_until = None;
        dev.modified = false;
        "test-confirmed"
    } else {
        // (the order of the keys does not count, as between dicts)
        if dev.running != dev.system {
            dev.apply_running(dev.system.clone())?;
        }
        dev.saved = dev.system.clone();
        dev.modified = false;
        "saved"
    };
    dev.events.push(event.into());
    Ok(())
}

/// `/discard.cgi`: back to the saved configuration; with `testmode`, the one in use too.
fn discard(dev: &mut Device, req: &Request<'_>) -> Result<(), String> {
    dev.system = dev.saved.clone();
    dev.modified = false;
    if req.form("testmode").is_some_and(|v| !v.is_empty()) {
        dev.running = dev.saved.clone();
        dev.test_until = None;
        dev.soft_restart(1.0)?;
        dev.events.push("test-discarded".into());
    }
    Ok(())
}

/// `_pppinfo_page`: the page airOS 6 builds with `pppinfo.cgi` and `lib/ppp_info.tmpl`.
fn pppinfo_page(dev: &Device, token: &str) -> Result<String, String> {
    let ppp = dev.pppoe_state()?;
    let text = |key: &str| ppp.get(key).and_then(Value::as_str).unwrap_or("");
    let labels = |lang: &str| tables::PPPINFO_LABELS.iter().find(|(l, _)| *l == lang);
    let lab = labels(&dev.ui_lang)
        .or_else(|| labels("en"))
        .map_or([""; 8], |(_, lab)| *lab);
    let error = ppp.get("error").map(|_| text("error"));
    let body = match error {
        Some(error @ "PPPoE is not enabled.") => {
            format!("<tr>\n<td valign=\"top\" colspan=\"2\">{error}</td>\n</tr>\n")
        }
        Some(_) => "<tr>\n<td valign=\"top\" colspan=\"2\">Not Connected</td>\n</tr>\n".to_owned(),
        None => {
            let fields = ["name", "iplocal", "ipremote", "dns1", "dns2"];
            let first: String = lab
                .iter()
                .zip(fields)
                .filter(|(_, field)| *field != "dns2" || !text(field).is_empty())
                .map(|(label, field)| {
                    format!(
                        "<tr><td class=\"f\">{label}:</td><td>{}</td></tr>\n",
                        text(field)
                    )
                })
                .collect();
            let time = tables::countdown(ppp["duration"].as_i64().unwrap_or(0));
            format!(
                "<tr>\n<td valign=\"top\">\n<table>\n{first}</table>\n\
                 </td><td valign=\"top\"><table>\n\
                 <tr><td class=\"f\">{}:</td><td>{time}</td></tr>\n\
                 <tr><td class=\"f\">{}:</td>\n\t<td>15628 (15.3 KiB)</td>\n</tr>\n\
                 <tr><td class=\"f\">{}:</td>\n\t<td>10677 (10.4 KiB)</td>\n</tr>\n\
                 </table></td>\n</tr>\n",
                lab[5], lab[6], lab[7]
            )
        }
    };
    let restart = if error.is_some_and(|e| e.contains("not enabled")) {
        ""
    } else {
        "<input type=\"button\" onClick=\"return refresh('/pppinfo.cgi?action=restartppp');\" \
         value=\" Restart Service \">"
    };
    Ok(format!(
        "<html><head><title>PPPoE Information</title></head><body class=\"popup\">\n\
         <form enctype=\"multipart/form-data\" action=\"/pppinfo.cgi\" method=\"POST\">\n\
         <input type=\"hidden\" name=\"token\" value=\"{token}\" />\n\
         <table cellspacing=\"0\" cellpadding=\"0\" align=\"center\">\n<tr><td>\n\
         <table cellspacing=\"0\" cellpadding=\"0\" class=\"listhead\" id=\"pppinfo\">\n\
         \x20 <tr><th colspan=\"2\">PPPoE Information</th></tr>\n{body}\
         </table>\n</td></tr>\n<tr><td>&nbsp;</td><td class=\"change\">\n{restart}\
         <input type=\"button\" onClick=\"return refresh('/pppinfo.cgi');\" \
         value=\" Refresh \">\n</td>\n</tr></table>\n</form>\n</body>\n</html>\n"
    ))
}

/// `_system_page`: the radio's capabilities, the test mode while something waits (its whole
/// time, not what is left of it), the upload's error and the form's token.
fn system_page(dev: &Device, token: &str, error: &str) -> String {
    let pending = if dev.modified || testing(dev) {
        let (testmode, left) = if testing(dev) {
            ("on", dev.test_secs.text())
        } else {
            ("", "0".to_owned())
        };
        format!("<script>var testmode = '{testmode}';\nvar testtime_left = {left};</script>")
    } else {
        String::new()
    };
    format!(
        "<html><body><script>var radio_caps = {};</script>{pending}<div id=\"error\">{error}</div>\
         <form id=\"sys_form\" enctype=\"multipart/form-data\" action=\"system.cgi\" \
         method=\"POST\">\n<input type=\"hidden\" name=\"token\" value=\"{token}\" /></form>\
         </body></html>",
        dev.radio_caps
    )
}
