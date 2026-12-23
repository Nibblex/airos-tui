//! Every text of `airos_tui/device/airview.py` in Spanish, against the repository's `python3 -I`
//! (INV-9, E03-REQ-23.3): in English a `tr()` that is lost changes nothing. The language is the
//! process's, so this binary has no other test that reads a message.

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_airview::port::session::{
    AIRVIEW_VIEWS, AirviewSession, airview_off_text, airview_text, management_radio_text,
    seconds_to_hms,
};
use airos_tui_testing::{command, run, without_python};
use serde_json::{Map, Value, json};

#[test]
fn no_live_test_here_passes_without_python() {
    without_python("no_live_test_here_passes_without_python", &[]);
}

const SECONDS: [i64; 6] = [1, 2, 60, 120, 3600, 7322];
/// Those at which the waveform's legend goes into one line, in English and in Spanish, and the ones
/// before them.
const WIDTHS: [usize; 5] = [71, 72, 80, 81, 100];

/// The same as the Python's below: the durations, what is said of each status, and what a dialog
/// draws after each of `steps` and, at the end, in every width.
fn texts(statuses: &[Value], steps: &[Value]) -> Vec<String> {
    let map = |status: &Value| status.as_object().expect("a status").clone();
    let mut out: Vec<String> = SECONDS.map(seconds_to_hms).to_vec();
    for status in statuses.iter().map(map) {
        out.push(airview_off_text(&status).unwrap());
        out.push(management_radio_text(&status).unwrap());
    }
    let utc = |second: i64| {
        let minutes = second.div_euclid(60);
        Ok(((minutes / 60 % 24) as u8, (minutes % 60) as u8))
    };
    let mut session = AirviewSession::new(Map::new());
    let mut draw = |session: &mut AirviewSession, width| {
        for view in AIRVIEW_VIEWS {
            out.push(airview_text(session, view, width, 12, 1_789_000_123.0, &utc).unwrap());
        }
    };
    draw(&mut session, 80);
    for step in steps {
        session.give_status(0.0, Some(map(&step[0])));
        let read = match &step[1] {
            Value::String(error) => Err(error.clone()),
            read => Ok(read),
        };
        session.give_read(read).unwrap();
        draw(&mut session, 80);
    }
    for width in WIDTHS {
        draw(&mut session, width);
    }
    out
}

/// Whether each waveform of the last widths has its legend in one line.
fn one_line(texts: &[String]) -> Vec<bool> {
    let last = &texts[texts.len() - WIDTHS.len() * AIRVIEW_VIEWS.len()..];
    let waveforms = last.iter().step_by(AIRVIEW_VIEWS.len());
    let legends = waveforms.map(|text| text.lines().nth(1).expect("its legend"));
    legends.map(|legend| legend.contains('•')).collect()
}

#[test]
fn every_text_is_pythons_in_spanish() {
    let script = r#"
import ast, os, time
from airos_tui.core.errors import AirOSError
from airos_tui.core.i18n import set_language
from airos_tui.device import airview
from airos_tui.device.airview import (AIRVIEW_VIEWS, AirviewSession, airview_off_text, airview_text,
                                      management_radio_text, seconds_to_hms)
assert set_language("es") == "es"
said, tr = set(), airview.tr
def noted(text, **values):
    said.add(text)
    return tr(text, **values)
airview.tr = noted
os.environ["TZ"] = "UTC"
time.tzset()
class Device:
    def status(self):
        return self.step[0]
    def airview_data(self):
        if isinstance(self.step[1], str):
            raise AirOSError(self.step[1])
        return self.step[1]
for seconds, widths, statuses, steps in lines():
    out = [seconds_to_hms(s) for s in seconds]
    for status in statuses:
        out += [airview_off_text(status), management_radio_text(status)]
    dev, clock = Device(), iter(range(0, 999, 2))
    session = AirviewSession(dev, lambda: next(clock))
    def draw(width):
        out.extend(airview_text(session, view, width, 12, 1789000123.0) for view in AIRVIEW_VIEWS)
    draw(80)
    for dev.step in steps:
        session.step()
        draw(80)
    for width in widths:
        draw(width)
    say(out)
calls = [node for node in ast.walk(ast.parse(open(airview.__file__).read()))
         if isinstance(node, ast.Call) and getattr(node.func, "id", "") in ("tr", "N_")]
texts = {call.args[0].value for call in calls if isinstance(call.args[0], ast.Constant)}
say(sorted(texts - said))
"#;
    let status = |airview: i64, radio: i64| json!({"services": {"airview": airview}, "provmode": {"status": radio, "timeout": 3661}});
    let read = |total: i64, noise: Value| {
        json!({
            "stFreqGridNumPts": 3, "stPowrMin": -125, "stPowrDel": 2, "stPowrNum": 2,
            "stFreqGridLabels": [50_956_250, 50_968_750, 50_981_250],
            "pwrHistogram": [[9, 8, 7], [1, 2, 3]], "totalSamples": [total, 10, 10],
            "latestPower": [5, 12, 30], "instantPower": [[4, 9, 28]], "mediumAnze": noise,
            "latestAnze": noise,
        })
    };
    let statuses = [status(0, -1), status(2, 1), status(3, -1)];
    let steps = [
        json!([status(2, -1), "HTTP 500"]),
        json!([status(2, -1), {}]),
        json!([status(2, -1), read(10, json!([]))]),
        json!([status(2, -1), "HTTP 500"]),
        json!([status(0, -1), read(11, json!([]))]),
        json!([status(3, 1), "HTTP 500"]),
        json!([status(2, -1), read(12, json!([[5, 9, 27]]))]),
    ];
    let english = texts(&statuses, &steps);
    // (read here, as no unit includes a file from outside its crate)
    let catalog = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/airos-tui-catalog/locales/es.json");
    assert!(install(&std::fs::read_to_string(catalog).unwrap()));
    assert_eq!(set_language("es"), "es");
    let spanish = texts(&statuses, &steps);
    let input = json!([SECONDS, WIDTHS, statuses, steps]);
    let answers = run(command(script), &[input]).expect("what python3 answers");
    let [python, never_said] = &answers[..] else {
        panic!("two answers: {answers:?}");
    };
    assert_eq!(*never_said, json!([]), "texts that no step says");
    let python = python.as_array().unwrap();
    assert_eq!(spanish.len(), python.len());
    for ((spanish, python), english) in spanish.iter().zip(python).zip(&english) {
        assert_eq!(json!(spanish), *python);
        assert_ne!(spanish, english);
    }
    assert_eq!(one_line(&english), [false, true, true, true, true]);
    assert_eq!(one_line(&spanish), [false, false, false, true, true]);
}
