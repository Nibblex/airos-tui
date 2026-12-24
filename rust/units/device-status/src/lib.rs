//! Python bindings for `airos_tui/device/status.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]
// Without the module (a front door links the crate as a plain library) nothing calls these.
#![cfg_attr(not(feature = "python-module"), allow(dead_code, unused_imports))]

use pyo3::prelude::*;

pub mod js;
pub mod port;

/// mimalloc: faster than the system allocator per call, and batches on all cores do not
/// serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub mod pyconv;
pub mod pynum;

#[allow(unused_imports)]
use pynum::Num;

/// The subclass that prints the message, made once per original class and kept, so every raise
/// of the class gives the same type. It pickles through `_unpickled_error`, since pickle looks the
/// name up and finds the original.
fn printing<'py>(
    py: Python<'py>,
    class: &Bound<'py, pyo3::types::PyType>,
) -> Option<Bound<'py, pyo3::types::PyType>> {
    static MADE: pyo3::sync::PyOnceLock<Py<pyo3::types::PyDict>> = pyo3::sync::PyOnceLock::new();
    let made = MADE
        .get_or_init(py, || pyo3::types::PyDict::new(py).unbind())
        .bind(py);
    if let Ok(Some(found)) = made.get_item(class) {
        return found.cast_into().ok();
    }
    let attrs = pyo3::types::PyDict::new(py);
    for key in ["__module__", "__qualname__", "__doc__"] {
        attrs.set_item(key, class.getattr(key).ok()?).ok()?;
    }
    // A bypassed initializer may leave the original __str__ without
    // fields it needs. Keep the recorded rendering independent of args.
    let globals = pyo3::types::PyDict::new(py);
    globals.set_item("native", NATIVE.get(py)?.bind(py)).ok()?;
    py.run(
        cr"
def render(self):
    state = BaseException.__dict__['__dict__'].__get__(self)
    if '_rust_anything_message' in state:
        return state['_rust_anything_message']
    return BaseException.__str__(self)

def reduce(self):
    state = BaseException.__dict__['__dict__'].__get__(self)
    if '_rust_anything_payload' in state:
        return (native._replay_error, (state['_rust_anything_payload'],), state)
    kind = f'{type(self).__module__}.{type(self).__name__}'
    return (native._unpickled_error, (kind, str(self)), state)
",
        Some(&globals),
        None,
    )
    .ok()?;
    attrs
        .set_item("__str__", globals.get_item("render").ok()??)
        .ok()?;
    attrs
        .set_item("__reduce__", globals.get_item("reduce").ok()??)
        .ok()?;
    let built = py
        .import("builtins")
        .ok()?
        .getattr("type")
        .ok()?
        .call1((class.name().ok()?, (class,), attrs))
        .ok()?;
    let kept = made
        .call_method1("setdefault", (class, &built))
        .unwrap_or(built);
    kept.cast_into().ok()
}

/// A `$error` message: `{"$error": {"type": "...", "message": ..., "args": [...]}}`. The
/// message is plain text or the lone-surrogate markers (`$utf16`, `$codepoints`), and `args`,
/// when recorded, are the original exception's constructor arguments, so the port raises the
/// class exactly as the original did (`ValueError("negative", -2)`, not one string).
fn encoded_error(message: &str) -> Option<PyErr> {
    let value: serde_json::Value = serde_json::from_str(message).ok()?;
    let error = value.get("$error")?;
    let kind = error.get("type")?.as_str()?;
    let encoded = error.get("message")?;
    let recorded_args = error.get("args").filter(|args| args.is_array());
    Python::attach(|py| {
        use pyo3::types::{PyList, PyString, PyType};

        const ORIGINAL_PACKAGES: &[&str] = &["airos_tui"];
        let builtins = py.import("builtins").ok()?;
        let text = pyconv::to_py(py, encoded)
            .ok()?
            .into_bound(py)
            .cast_into::<PyString>()
            .ok()?;
        let class = match kind.rsplit_once('.') {
            Some((module, name)) => {
                let loaded = py.import("sys").ok()?.getattr("modules").ok()?;
                let top = module.split('.').next().unwrap_or(module);
                let target = match loaded.get_item(module) {
                    Ok(module) => module,
                    Err(_) if ORIGINAL_PACKAGES.contains(&top) => {
                        py.import(module).ok()?.into_any()
                    }
                    Err(_) => return None,
                };
                target.getattr(name).ok()?.cast_into::<PyType>().ok()?
            }
            // The recorder qualifies every non-builtin class, even if the
            // source module also defines a TypeError or KeyError.
            None => builtins.getattr(kind).ok()?.cast_into::<PyType>().ok()?,
        };
        if !class
            .is_subclass_of::<pyo3::exceptions::PyException>()
            .ok()?
        {
            return None;
        }
        let value = if let Some(args) = recorded_args {
            let list = PyList::empty(py);
            for argument in args.as_array()? {
                list.append(pyconv::to_py(py, argument).ok()?).ok()?;
            }
            let tuple = pyo3::types::PyTuple::new(py, list.iter()).ok()?;
            // BaseException.args can contain *more* than __init__ accepts.
            // Preserve normal construction (including any extra fields) when
            // possible, else allocate the original class without its initializer.
            let value = match class.call1(&tuple) {
                Ok(value) if value.get_type().is(&class) => value,
                _ => {
                    let base = builtins.getattr("BaseException").ok()?;
                    let needs_text = !class
                        .getattr("__str__")
                        .ok()?
                        .is(&base.getattr("__str__").ok()?);
                    let target = if needs_text {
                        printing(py, &class)?
                    } else {
                        class.clone()
                    };
                    let value = base
                        .call_method1("__new__", (&target,))
                        .or_else(|_| target.call_method1("__new__", (&target,)))
                        .ok()?;
                    if !value.get_type().is(&target) {
                        return None;
                    }
                    if needs_text {
                        let state = base
                            .getattr("__dict__")
                            .ok()?
                            .get_item("__dict__")
                            .ok()?
                            .call_method1("__get__", (&value,))
                            .ok()?;
                        state.set_item("_rust_anything_message", &text).ok()?;
                        state.set_item("_rust_anything_payload", message).ok()?;
                    }
                    value
                }
            };
            builtins
                .getattr("BaseException")
                .ok()?
                .getattr("args")
                .ok()?
                .call_method1("__set__", (&value, &tuple))
                .ok()?;
            if value.is_instance_of::<pyo3::exceptions::PyOSError>() {
                for key in ["filename", "filename2", "winerror"] {
                    if let Some(v) = error.get(key) {
                        // Resolve the actual field without running getters or
                        // __setattr__. A subclass may override a slot with a property.
                        let lookup = py.import("inspect").ok()?.getattr("getattr_static").ok()?;
                        let field = lookup.call1((value.get_type(), key, py.None())).ok()?;
                        let setter = lookup
                            .call1((field.get_type(), "__set__", py.None()))
                            .ok()?;
                        let restored = pyconv::to_py(py, v).ok()?;
                        if setter.is_none() {
                            // On Unix, winerror can be an ordinary instance attribute.
                            builtins
                                .getattr("BaseException")
                                .ok()?
                                .getattr("__dict__")
                                .ok()?
                                .get_item("__dict__")
                                .ok()?
                                .call_method1("__get__", (&value,))
                                .ok()?
                                .set_item(key, restored)
                                .ok()?;
                        } else {
                            setter.call1((&field, &value, restored)).ok()?;
                        }
                    }
                }
            }
            value
        } else if class.is(&builtins.getattr("KeyError").ok()?) {
            let key = py
                .import("ast")
                .ok()?
                .call_method1("literal_eval", (&text,))
                .ok()?;
            class.call1((key,)).ok()?
        } else {
            match class.call1((&text,)) {
                Ok(value) if value.is_instance(&class).ok()? => value,
                _ => {
                    let value = class.call_method1("__new__", (&class, &text)).ok()?;
                    if !value.is_instance(&class).ok()? {
                        return None;
                    }
                    builtins
                        .getattr("BaseException")
                        .ok()?
                        .getattr("args")
                        .ok()?
                        .call_method1("__set__", (&value, (&text,)))
                        .ok()?;
                    value
                }
            }
        };
        Some(PyErr::from_value(value))
    })
}

fn error(message: String) -> PyErr {
    if let Some(error) = encoded_error(&message) {
        return error;
    }
    use pyo3::exceptions as e;
    const ORIGINAL_PACKAGES: &[&str] = &["airos_tui"];
    /// The class made without running its `__init__`, for a constructor that takes other arguments
    /// than the message (or none): `__new__` keeps the message as the exception's `args`. A class
    /// whose own `__str__` reads what its `__init__` would have set is raised through a subclass of
    /// the same name and module that prints the message, so `except` on the class still catches it.
    fn without_init<'py>(
        py: Python<'py>,
        class: &Bound<'py, pyo3::types::PyType>,
        text: &str,
    ) -> Option<Bound<'py, PyAny>> {
        let builtins = py.import("builtins").ok()?;
        let base_str = builtins
            .getattr("BaseException")
            .ok()?
            .getattr("__str__")
            .ok()?;
        let target = if class.getattr("__str__").ok()?.is(&base_str) {
            class.clone()
        } else {
            printing(py, class)?
        };
        let value = target.call_method1("__new__", (&target, text)).ok()?;
        // A `__new__` of the class's own may hand back another object: leave that one alone.
        if !value.is_instance(class).ok()? {
            return None;
        }
        // It may also drop its arguments: the message goes in `args` either way, through
        // `BaseException.args` itself, since the class may override `__setattr__`.
        builtins
            .getattr("BaseException")
            .ok()?
            .getattr("args")
            .ok()?
            .call_method1("__set__", (&value, (text,)))
            .ok()?;
        Some(value)
    }
    /// `Err("Kind: text")` for a `Kind` the match below does not know: a built-in exception's name or
    /// `package.module.Class`, called with the text, or made without its `__init__` when that takes
    /// other arguments. None when it names no `Exception` subclass or no instance can be made.
    fn named_error(kind: &str, text: &str) -> Option<PyErr> {
        Python::attach(|py| {
            // Each dotted part must be a Python identifier, by Python's own rules (`str.isidentifier`).
            let identifier = |part: &str| {
                pyo3::types::PyString::new(py, part)
                    .call_method0("isidentifier")
                    .and_then(|ok| ok.extract::<bool>())
                    .unwrap_or(false)
            };
            if !kind.split('.').all(identifier) {
                return None;
            }
            let (module, name) = kind.rsplit_once('.').unwrap_or(("builtins", kind));
            let target_mod = if module == "builtins" {
                py.import("builtins").ok()?.into_any()
            } else {
                let sys_modules = py.import("sys").ok()?.getattr("modules").ok()?;
                let top = module.split('.').next().unwrap_or(module);
                match sys_modules.get_item(module) {
                    Ok(loaded) => loaded,
                    Err(_) if ORIGINAL_PACKAGES.contains(&top) => {
                        py.import(module).ok()?.into_any()
                    }
                    Err(_) => return None,
                }
            };
            let class = target_mod.getattr(name).ok()?;
            let class = class.cast_into::<pyo3::types::PyType>().ok()?;
            if !class
                .is_subclass_of::<pyo3::exceptions::PyException>()
                .ok()?
            {
                return None;
            }
            let value = match class.call1((text,)) {
                Ok(value) if value.is_instance(&class).ok()? => value,
                _ => without_init(py, &class, text)?,
            };
            Some(PyErr::from_value(value))
        })
    }
    let (kind, text) = message.split_once(": ").unwrap_or(("", message.as_str()));
    let text = text.to_string();
    match kind {
        "TypeError" => e::PyTypeError::new_err(text),
        "KeyError" => key_error(text),
        "IndexError" => e::PyIndexError::new_err(text),
        "OverflowError" => e::PyOverflowError::new_err(text),
        "ZeroDivisionError" => e::PyZeroDivisionError::new_err(text),
        "AttributeError" => e::PyAttributeError::new_err(text),
        "RuntimeError" => e::PyRuntimeError::new_err(text),
        "NotImplementedError" => e::PyNotImplementedError::new_err(text),
        "LookupError" => e::PyLookupError::new_err(text),
        "ArithmeticError" => e::PyArithmeticError::new_err(text),
        "UnicodeError" => e::PyUnicodeError::new_err(text),
        "ValueError" => e::PyValueError::new_err(text),
        _ => named_error(kind, &text).unwrap_or_else(|| e::PyValueError::new_err(message)),
    }
}

fn key_error(text: String) -> PyErr {
    if text.is_empty() {
        return pyo3::exceptions::PyKeyError::new_err(());
    }
    let key = Python::attach(|py| {
        let literal = py
            .import("ast")
            .ok()?
            .call_method1("literal_eval", (&text,))
            .ok()
            .filter(|key| {
                key.repr()
                    .and_then(|r| r.extract::<String>())
                    .is_ok_and(|r| r == text)
            });
        if let Some(key) = literal {
            return Some(key.unbind());
        }
        static PRINTED: pyo3::sync::PyOnceLock<Option<Py<PyAny>>> = pyo3::sync::PyOnceLock::new();
        let printed = PRINTED.get_or_init(py, || {
            let globals = pyo3::types::PyDict::new(py);
            py.run(
                cr"
class KeyText(str):
    __slots__ = ()
    def __repr__(self):
        return str.__str__(self)
    def __reduce__(self):
        return (str, (str.__str__(self),))
",
                Some(&globals),
                None,
            )
            .ok()?;
            Some(globals.get_item("KeyText").ok()??.unbind())
        });
        Some(printed.as_ref()?.bind(py).call1((&text,)).ok()?.unbind())
    });
    match key {
        Some(key) => pyo3::exceptions::PyKeyError::new_err((key,)),
        None => pyo3::exceptions::PyKeyError::new_err(text),
    }
}

/// Batch verification needs the exception the scalar binding actually raises.
#[pyfunction]
#[pyo3(name = "_replay_error")]
fn replay_error(py: Python<'_>, payload: String) -> Py<PyAny> {
    error(payload).into_value(py).into_any()
}

/// The native module, kept so `error()` can name `_unpickled_error` for pickle.
static NATIVE: pyo3::sync::PyOnceLock<Py<PyModule>> = pyo3::sync::PyOnceLock::new();

/// What unpickling (or copying) an error of an original class calls: the error `error()` raises
/// for `kind: text`.
#[pyfunction]
#[pyo3(name = "_unpickled_error")]
fn unpickled_error(py: Python<'_>, kind: &str, text: &str) -> Py<PyAny> {
    error(format!("{kind}: {text}"))
        .value(py)
        .clone()
        .into_any()
        .unbind()
}

mod py_str {
    use pyo3::prelude::*;
    use pyo3::types::PyString;

    fn lone(obj: &Bound<'_, PyAny>) -> bool {
        obj.is_instance_of::<PyString>() && obj.extract::<String>().is_err()
    }

    fn refused(name: &str) -> PyErr {
        pyo3::exceptions::PyTypeError::new_err(format!(
            "argument '{name}': str holds a lone surrogate, which a Rust String cannot hold"
        ))
    }

    #[allow(dead_code)]
    fn one(obj: &Bound<'_, PyAny>, name: &str) -> PyResult<String> {
        obj.extract::<String>()
            .map_err(|e| if lone(obj) { refused(name) } else { e })
    }

    #[allow(dead_code)]
    fn optional(obj: &Bound<'_, PyAny>, name: &str) -> PyResult<Option<String>> {
        if obj.is_none() {
            Ok(None)
        } else {
            one(obj, name).map(Some)
        }
    }

    #[allow(dead_code)]
    fn list(obj: &Bound<'_, PyAny>, name: &str) -> PyResult<Vec<String>> {
        obj.extract::<Vec<String>>().map_err(|e| {
            let holds_lone = !obj.is_instance_of::<PyString>()
                && obj
                    .try_iter()
                    .is_ok_and(|items| items.flatten().any(|x| lone(&x)));
            if holds_lone { refused(name) } else { e }
        })
    }

    pub fn one_full_version(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "full_version")
    }

    pub fn optional_flavor(obj: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        optional(obj, "flavor")
    }
}

fn format_pppoe_inner(info: Bound<'_, PyAny>) -> Result<String, String> {
    let info: serde_json::Value = crate::pyconv::FromPy::from_py(&info)?;
    let out = port::format_pppoe(info)?;
    Ok(out)
}

/// `format_pppoe`.
#[pyfunction]
#[pyo3(name = "format_pppoe", signature = (info))]
fn format_pppoe_py(info: Bound<'_, PyAny>) -> PyResult<String> {
    format_pppoe_inner(info).map_err(crate::error)
}

fn pppoe_line_inner(info: Bound<'_, PyAny>) -> Result<String, String> {
    let info: serde_json::Value = crate::pyconv::FromPy::from_py(&info)?;
    let out = port::pppoe_line(info)?;
    Ok(out)
}

/// `pppoe_line`.
#[pyfunction]
#[pyo3(name = "pppoe_line", signature = (info))]
fn pppoe_line_py(info: Bound<'_, PyAny>) -> PyResult<String> {
    pppoe_line_inner(info).map_err(crate::error)
}

fn wireless_mode_label_inner(mode: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let mode: serde_json::Value = crate::pyconv::FromPy::from_py(&mode)?;
    let out = port::wireless_mode_label(mode)?;
    Ok(out)
}

/// `wireless_mode_label`.
#[pyfunction]
#[pyo3(name = "wireless_mode_label", signature = (mode))]
fn wireless_mode_label_py(py: Python<'_>, mode: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    wireless_mode_label_inner(mode)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn fmt_bytes_if_inner(n: Bound<'_, PyAny>) -> Result<String, String> {
    let n: serde_json::Value = crate::pyconv::FromPy::from_py(&n)?;
    let out = port::fmt_bytes_if(n)?;
    Ok(out)
}

/// `fmt_bytes_if`.
#[pyfunction]
#[pyo3(name = "fmt_bytes_if", signature = (n))]
fn fmt_bytes_if_py(n: Bound<'_, PyAny>) -> PyResult<String> {
    fmt_bytes_if_inner(n).map_err(crate::error)
}

fn fmt_distance_inner(meters: Bound<'_, PyAny>, minimum: bool) -> Result<Option<String>, String> {
    let meters: serde_json::Value = crate::pyconv::FromPy::from_py(&meters)?;
    let out = port::fmt_distance(meters, minimum)?;
    Ok(out)
}

/// `fmt_distance`.
#[pyfunction]
#[pyo3(name = "fmt_distance", signature = (meters, minimum=true))]
fn fmt_distance_py(meters: Bound<'_, PyAny>, minimum: bool) -> PyResult<Option<String>> {
    fmt_distance_inner(meters, minimum).map_err(crate::error)
}

fn no_ack_distance_inner(chanbw: Bound<'_, PyAny>) -> Result<i64, String> {
    let chanbw: serde_json::Value = crate::pyconv::FromPy::from_py(&chanbw)?;
    let out = port::no_ack_distance(chanbw)?;
    Ok(out)
}

/// `no_ack_distance`.
#[pyfunction]
#[pyo3(name = "no_ack_distance", signature = (chanbw))]
fn no_ack_distance_py(chanbw: Bound<'_, PyAny>) -> PyResult<i64> {
    no_ack_distance_inner(chanbw).map_err(crate::error)
}

fn distance_limit_reached_inner(meters: f64, st: Bound<'_, PyAny>) -> Result<bool, String> {
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let out = port::distance_limit_reached(meters, st)?;
    Ok(out)
}

/// `distance_limit_reached`.
#[pyfunction]
#[pyo3(name = "distance_limit_reached", signature = (meters, st))]
fn distance_limit_reached_py(meters: f64, st: Bound<'_, PyAny>) -> PyResult<bool> {
    distance_limit_reached_inner(meters, st).map_err(crate::error)
}

fn coordinates_inner(
    st: Bound<'_, PyAny>,
    cfg: Option<Bound<'_, PyAny>>,
    sta: Option<Bound<'_, PyAny>>,
) -> Result<Option<serde_json::Value>, String> {
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let cfg: Option<serde_json::Value> = match &cfg {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let sta: Option<serde_json::Value> = match &sta {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::coordinates(st, cfg, sta)?;
    Ok(out)
}

/// `coordinates`.
#[pyfunction]
#[pyo3(name = "coordinates", signature = (st, cfg=None, sta=None))]
fn coordinates_py(
    py: Python<'_>,
    st: Bound<'_, PyAny>,
    cfg: Option<Bound<'_, PyAny>>,
    sta: Option<Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    coordinates_inner(st, cfg, sta)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn distance_between_inner(a: Bound<'_, PyAny>, b: Bound<'_, PyAny>) -> Result<f64, String> {
    let a: serde_json::Value = crate::pyconv::FromPy::from_py(&a)?;
    let b: serde_json::Value = crate::pyconv::FromPy::from_py(&b)?;
    let out = port::distance_between(a, b)?;
    Ok(out)
}

/// `distance_between`.
#[pyfunction]
#[pyo3(name = "distance_between", signature = (a, b))]
fn distance_between_py(a: Bound<'_, PyAny>, b: Bound<'_, PyAny>) -> PyResult<f64> {
    distance_between_inner(a, b).map_err(crate::error)
}

fn gps_rows_inner(gps: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let gps: serde_json::Value = crate::pyconv::FromPy::from_py(&gps)?;
    let out = port::gps_rows(gps)?;
    Ok(out)
}

/// `gps_rows`.
#[pyfunction]
#[pyo3(name = "gps_rows", signature = (gps))]
fn gps_rows_py(py: Python<'_>, gps: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    gps_rows_inner(gps)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn service_uptime_inner(service: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let service: serde_json::Value = crate::pyconv::FromPy::from_py(&service)?;
    let out = port::service_uptime(service)?;
    Ok(out)
}

/// `service_uptime`.
#[pyfunction]
#[pyo3(name = "service_uptime", signature = (service))]
fn service_uptime_py(service: Bound<'_, PyAny>) -> PyResult<Option<String>> {
    service_uptime_inner(service).map_err(crate::error)
}

fn tdd_framing_inner(polling: Bound<'_, PyAny>) -> Result<String, String> {
    let polling: serde_json::Value = crate::pyconv::FromPy::from_py(&polling)?;
    let out = port::tdd_framing(polling)?;
    Ok(out)
}

/// `tdd_framing`.
#[pyfunction]
#[pyo3(name = "tdd_framing", signature = (polling))]
fn tdd_framing_py(polling: Bound<'_, PyAny>) -> PyResult<String> {
    tdd_framing_inner(polling).map_err(crate::error)
}

fn ethernet_rows_inner(ifaces: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let ifaces: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&ifaces)?;
    let out = port::ethernet_rows(ifaces)?;
    Ok(out)
}

/// `ethernet_rows`.
#[pyfunction]
#[pyo3(name = "ethernet_rows", signature = (ifaces))]
fn ethernet_rows_py(py: Python<'_>, ifaces: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    ethernet_rows_inner(ifaces)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn remote_rows_inner(sta: Bound<'_, PyAny>, ptmp_ap: bool) -> Result<serde_json::Value, String> {
    let sta: serde_json::Value = crate::pyconv::FromPy::from_py(&sta)?;
    let out = port::remote_rows(sta, ptmp_ap)?;
    Ok(out)
}

/// `remote_rows`.
#[pyfunction]
#[pyo3(name = "remote_rows", signature = (sta, ptmp_ap))]
fn remote_rows_py(py: Python<'_>, sta: Bound<'_, PyAny>, ptmp_ap: bool) -> PyResult<Py<PyAny>> {
    remote_rows_inner(sta, ptmp_ap)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn wlan_disabled_inner(st: Bound<'_, PyAny>) -> Result<bool, String> {
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let out = port::wlan_disabled(st)?;
    Ok(out)
}

/// `wlan_disabled`.
#[pyfunction]
#[pyo3(name = "wlan_disabled", signature = (st))]
fn wlan_disabled_py(st: Bound<'_, PyAny>) -> PyResult<bool> {
    wlan_disabled_inner(st).map_err(crate::error)
}

fn format_status_inner(
    st: Bound<'_, PyAny>,
    flavor: Option<String>,
    full_version: String,
    ntp: Option<bool>,
    cfg: Option<Bound<'_, PyAny>>,
    board: Option<Bound<'_, PyAny>>,
) -> Result<String, String> {
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let cfg: Option<serde_json::Value> = match &cfg {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let board: Option<serde_json::Value> = match &board {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::format_status(st, flavor, full_version, ntp, cfg, board)?;
    Ok(out)
}

/// `format_status`.
#[pyfunction]
#[pyo3(name = "format_status", signature = (st, flavor, full_version=String::from(""), ntp=None, cfg=None, board=None))]
fn format_status_py(
    st: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
    #[pyo3(from_py_with = crate::py_str::one_full_version)] full_version: String,
    ntp: Option<bool>,
    cfg: Option<Bound<'_, PyAny>>,
    board: Option<Bound<'_, PyAny>>,
) -> PyResult<String> {
    format_status_inner(st, flavor, full_version, ntp, cfg, board).map_err(crate::error)
}

fn short_status_inner(st: Bound<'_, PyAny>) -> Result<String, String> {
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let out = port::short_status(st)?;
    Ok(out)
}

/// `short_status`.
#[pyfunction]
#[pyo3(name = "short_status", signature = (st))]
fn short_status_py(st: Bound<'_, PyAny>) -> PyResult<String> {
    short_status_inner(st).map_err(crate::error)
}

fn power_report_inner(changes: Bound<'_, PyAny>, st: Bound<'_, PyAny>) -> Result<String, String> {
    let changes: serde_json::Value = crate::pyconv::FromPy::from_py(&changes)?;
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let out = port::power_report(changes, st)?;
    Ok(out)
}

/// `power_report`.
#[pyfunction]
#[pyo3(name = "power_report", signature = (changes, st))]
fn power_report_py(changes: Bound<'_, PyAny>, st: Bound<'_, PyAny>) -> PyResult<String> {
    power_report_inner(changes, st).map_err(crate::error)
}

#[cfg(feature = "python-module")]
#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let _ = crate::NATIVE.set(m.py(), m.clone().unbind());
    m.add_function(wrap_pyfunction!(crate::unpickled_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::replay_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::format_pppoe_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::pppoe_line_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::wireless_mode_label_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::fmt_bytes_if_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::fmt_distance_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::no_ack_distance_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::distance_limit_reached_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::coordinates_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::distance_between_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::gps_rows_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::service_uptime_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::tdd_framing_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ethernet_rows_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::remote_rows_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::wlan_disabled_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::format_status_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::short_status_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::power_report_py, m)?)?;
    Ok(())
}
