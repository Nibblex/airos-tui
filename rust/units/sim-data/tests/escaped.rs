//! `py::escaped`: a dict as the bridge writes it, the rule of `marker_shaped` in `src/pyconv.rs`.
//! A dict whose one key is a marker's exact name, or whose two keys are `$object` and `attrs` or
//! `$repr` and `text`, goes under `{"$object": ...}`; any other dict, an empty key's included,
//! stays as it is.

use airos_tui_sim_data::port::py::escaped;
use serde_json::{Value, json};

fn escape(v: Value) -> Value {
    match v {
        Value::Object(map) => escaped(map),
        other => other,
    }
}

#[test]
fn a_dict_that_reads_like_a_marker_goes_under_object() {
    for marker in ["$int", "$tuple", "$object", "$bytes", "$uuid"] {
        let dict = json!({ marker: "5" });
        assert_eq!(escape(dict.clone()), json!({ "$object": dict }), "{marker}");
    }
    for shape in [
        json!({"$object": "Foo", "attrs": "y"}),
        json!({"$repr": "r", "text": "t"}),
    ] {
        assert_eq!(escape(shape.clone()), json!({ "$object": shape }));
    }
}

#[test]
fn any_other_dict_stays_as_it_is() {
    for dict in [
        json!({}),
        json!({"": "x"}),
        json!({" ": "x"}),
        json!({"$foo": "bar"}),
        json!({"$int ": "5"}),
        json!({"$int $num": "5"}),
        json!({"a": "b"}),
        json!({"$int": "5", "más": "1"}),
        json!({"$object": "Foo", "text": "y"}),
        json!({"$repr": "r", "attrs": "t"}),
        json!({"$object": "Foo", "attrs": "y", "z": "w"}),
    ] {
        assert_eq!(escape(dict.clone()), dict);
    }
}
