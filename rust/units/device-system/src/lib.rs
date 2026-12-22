//! Python bindings for `airos_tui/device/system.py`: generated from the signatures in `port.rs` by rust-anything.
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

    pub fn one_code(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "code")
    }

    pub fn one_current(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "current")
    }

    pub fn one_field(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "field")
    }

    pub fn one_full_version(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "full_version")
    }

    pub fn one_key(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "key")
    }

    pub fn one_meters(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "meters")
    }

    pub fn one_name(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "name")
    }

    pub fn one_new(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "new")
    }

    pub fn one_password(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "password")
    }

    pub fn one_text(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "text")
    }

    pub fn one_username(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "username")
    }

    pub fn one_zone(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "zone")
    }

    pub fn optional_flavor(obj: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        optional(obj, "flavor")
    }
}

fn device_name_inner(
    cfg: Bound<'_, PyAny>,
    flavor: Option<String>,
    board: Bound<'_, PyAny>,
) -> Result<String, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::device_name(cfg, flavor, board)?;
    Ok(out)
}

/// `device_name`.
#[pyfunction]
#[pyo3(name = "device_name", signature = (cfg, flavor, board))]
fn device_name_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
    board: Bound<'_, PyAny>,
) -> PyResult<String> {
    device_name_inner(cfg, flavor, board).map_err(crate::error)
}

fn device_name_problem_inner(
    name: String,
    flavor: Option<String>,
) -> Result<Option<String>, String> {
    let out = port::device_name_problem(name, flavor)?;
    Ok(out)
}

/// `device_name_problem`.
#[pyfunction]
#[pyo3(name = "device_name_problem", signature = (name, flavor))]
fn device_name_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_name)] name: String,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
) -> PyResult<Option<String>> {
    device_name_problem_inner(name, flavor).map_err(crate::error)
}

fn device_name_updates_inner(
    name: String,
    flavor: Option<String>,
    board: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::device_name_updates(name, flavor, board)?;
    Ok(out)
}

/// `device_name_updates`.
#[pyfunction]
#[pyo3(name = "device_name_updates", signature = (name, flavor, board))]
fn device_name_updates_py(
    py: Python<'_>,
    #[pyo3(from_py_with = crate::py_str::one_name)] name: String,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
    board: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    device_name_updates_inner(name, flavor, board)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn time_zones_inner(board: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::time_zones(board)?;
    Ok(out)
}

/// `time_zones`.
#[pyfunction]
#[pyo3(name = "time_zones", signature = (board))]
fn time_zones_py(py: Python<'_>, board: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    time_zones_inner(board)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn zone_label_inner(zone: String, board: Bound<'_, PyAny>) -> Result<String, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::zone_label(zone, board)?;
    Ok(out)
}

/// `zone_label`.
#[pyfunction]
#[pyo3(name = "zone_label", signature = (zone, board))]
fn zone_label_py(
    #[pyo3(from_py_with = crate::py_str::one_zone)] zone: String,
    board: Bound<'_, PyAny>,
) -> PyResult<String> {
    zone_label_inner(zone, board).map_err(crate::error)
}

fn zone_short_inner(zone: String, board: Bound<'_, PyAny>) -> Result<String, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::zone_short(zone, board)?;
    Ok(out)
}

/// `zone_short`.
#[pyfunction]
#[pyo3(name = "zone_short", signature = (zone, board))]
fn zone_short_py(
    #[pyo3(from_py_with = crate::py_str::one_zone)] zone: String,
    board: Bound<'_, PyAny>,
) -> PyResult<String> {
    zone_short_inner(zone, board).map_err(crate::error)
}

fn date_settings_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::date_settings(cfg)?;
    Ok(out)
}

/// `date_settings`.
#[pyfunction]
#[pyo3(name = "date_settings", signature = (cfg))]
fn date_settings_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    date_settings_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn startup_date_inner(text: String) -> Result<Option<serde_json::Value>, String> {
    let out = port::startup_date(text)?;
    Ok(out)
}

/// `startup_date`.
#[pyfunction]
#[pyo3(name = "startup_date", signature = (text))]
fn startup_date_py(
    py: Python<'_>,
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<Py<PyAny>> {
    startup_date_inner(text)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn date_problem_inner(field: String, value: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::date_problem(field, value)?;
    Ok(out)
}

/// `date_problem`.
#[pyfunction]
#[pyo3(name = "date_problem", signature = (field, value))]
fn date_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_field)] field: String,
    value: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    date_problem_inner(field, value).map_err(crate::error)
}

fn plan_date_inner(ds: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let ds: serde_json::Value = crate::pyconv::FromPy::from_py(&ds)?;
    let out = port::plan_date(ds)?;
    Ok(out)
}

/// `plan_date`.
#[pyfunction]
#[pyo3(name = "plan_date", signature = (ds))]
fn plan_date_py(py: Python<'_>, ds: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_date_inner(ds)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn reset_wait_inner(board: Bound<'_, PyAny>) -> Result<i64, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::reset_wait(board)?;
    Ok(out)
}

/// `reset_wait`.
#[pyfunction]
#[pyo3(name = "reset_wait", signature = (board))]
fn reset_wait_py(board: Bound<'_, PyAny>) -> PyResult<i64> {
    reset_wait_inner(board).map_err(crate::error)
}

fn support_filename_inner(full_version: String, board: Bound<'_, PyAny>) -> Result<String, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::support_filename(full_version, board)?;
    Ok(out)
}

/// `support_filename`.
#[pyfunction]
#[pyo3(name = "support_filename", signature = (full_version, board))]
fn support_filename_py(
    #[pyo3(from_py_with = crate::py_str::one_full_version)] full_version: String,
    board: Bound<'_, PyAny>,
) -> PyResult<String> {
    support_filename_inner(full_version, board).map_err(crate::error)
}

fn backup_filename_inner(full_version: String, board: Bound<'_, PyAny>) -> Result<String, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::backup_filename(full_version, board)?;
    Ok(out)
}

/// `backup_filename`.
#[pyfunction]
#[pyo3(name = "backup_filename", signature = (full_version, board))]
fn backup_filename_py(
    #[pyo3(from_py_with = crate::py_str::one_full_version)] full_version: String,
    board: Bound<'_, PyAny>,
) -> PyResult<String> {
    backup_filename_inner(full_version, board).map_err(crate::error)
}

fn backup_config_part_inner(text: String) -> Result<Option<String>, String> {
    let out = port::backup_config_part(text)?;
    Ok(out)
}

/// `backup_config_part`.
#[pyfunction]
#[pyo3(name = "backup_config_part", signature = (text))]
fn backup_config_part_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<Option<String>> {
    backup_config_part_inner(text).map_err(crate::error)
}

fn backup_kind_inner(text: String) -> Result<Option<String>, String> {
    let out = port::backup_kind(text)?;
    Ok(out)
}

/// `backup_kind`.
#[pyfunction]
#[pyo3(name = "backup_kind", signature = (text))]
fn backup_kind_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<Option<String>> {
    backup_kind_inner(text).map_err(crate::error)
}

fn password_problem_inner(
    new: String,
    current: String,
    longest: Option<i64>,
) -> Result<Option<String>, String> {
    let out = port::password_problem(new, current, longest)?;
    Ok(out)
}

/// `password_problem`.
#[pyfunction]
#[pyo3(name = "password_problem", signature = (new, current=String::from(""), longest=None))]
fn password_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_new)] new: String,
    #[pyo3(from_py_with = crate::py_str::one_current)] current: String,
    longest: Option<i64>,
) -> PyResult<Option<String>> {
    password_problem_inner(new, current, longest).map_err(crate::error)
}

fn airview_offered_inner(board: Bound<'_, PyAny>) -> Result<bool, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::airview_offered(board)?;
    Ok(out)
}

/// `airview_offered`.
#[pyfunction]
#[pyo3(name = "airview_offered", signature = (board))]
fn airview_offered_py(board: Bound<'_, PyAny>) -> PyResult<bool> {
    airview_offered_inner(board).map_err(crate::error)
}

fn device_switches_inner(board: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::device_switches(board)?;
    Ok(out)
}

/// `device_switches`.
#[pyfunction]
#[pyo3(name = "device_switches", signature = (board))]
fn device_switches_py(py: Python<'_>, board: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    device_switches_inner(board)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn switch_on_inner(cfg: Bound<'_, PyAny>, key: String) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::switch_on(cfg, key)?;
    Ok(out)
}

/// `switch_on`.
#[pyfunction]
#[pyo3(name = "switch_on", signature = (cfg, key))]
fn switch_on_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_key)] key: String,
) -> PyResult<bool> {
    switch_on_inner(cfg, key).map_err(crate::error)
}

fn ui_language_inner(cfg: Bound<'_, PyAny>) -> Result<String, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::ui_language(cfg)?;
    Ok(out)
}

/// `ui_language`.
#[pyfunction]
#[pyo3(name = "ui_language", signature = (cfg))]
fn ui_language_py(cfg: Bound<'_, PyAny>) -> PyResult<String> {
    ui_language_inner(cfg).map_err(crate::error)
}

fn language_name_inner(code: String, languages: Bound<'_, PyAny>) -> Result<String, String> {
    let languages: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&languages)?;
    let out = port::language_name(code, languages)?;
    Ok(out)
}

/// `language_name`.
#[pyfunction]
#[pyo3(name = "language_name", signature = (code, languages))]
fn language_name_py(
    #[pyo3(from_py_with = crate::py_str::one_code)] code: String,
    languages: Bound<'_, PyAny>,
) -> PyResult<String> {
    language_name_inner(code, languages).map_err(crate::error)
}

fn tdd_reporting_offered_inner(
    st: Bound<'_, PyAny>,
    board: Bound<'_, PyAny>,
) -> Result<bool, String> {
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::tdd_reporting_offered(st, board)?;
    Ok(out)
}

/// `tdd_reporting_offered`.
#[pyfunction]
#[pyo3(name = "tdd_reporting_offered", signature = (st, board))]
fn tdd_reporting_offered_py(st: Bound<'_, PyAny>, board: Bound<'_, PyAny>) -> PyResult<bool> {
    tdd_reporting_offered_inner(st, board).map_err(crate::error)
}

fn tdd_reporting_editable_inner(st: Bound<'_, PyAny>) -> Result<bool, String> {
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let out = port::tdd_reporting_editable(st)?;
    Ok(out)
}

/// `tdd_reporting_editable`.
#[pyfunction]
#[pyo3(name = "tdd_reporting_editable", signature = (st))]
fn tdd_reporting_editable_py(st: Bound<'_, PyAny>) -> PyResult<bool> {
    tdd_reporting_editable_inner(st).map_err(crate::error)
}

fn tdd_reporting_inner(cfg: Bound<'_, PyAny>) -> Result<i64, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::tdd_reporting(cfg)?;
    Ok(out)
}

/// `tdd_reporting`.
#[pyfunction]
#[pyo3(name = "tdd_reporting", signature = (cfg))]
fn tdd_reporting_py(cfg: Bound<'_, PyAny>) -> PyResult<i64> {
    tdd_reporting_inner(cfg).map_err(crate::error)
}

fn management_radio_offered_inner(board: Bound<'_, PyAny>) -> Result<bool, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::management_radio_offered(board)?;
    Ok(out)
}

/// `management_radio_offered`.
#[pyfunction]
#[pyo3(name = "management_radio_offered", signature = (board))]
fn management_radio_offered_py(board: Bound<'_, PyAny>) -> PyResult<bool> {
    management_radio_offered_inner(board).map_err(crate::error)
}

fn provmode_startup_inner(cfg: Bound<'_, PyAny>) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::provmode_startup(cfg)?;
    Ok(out)
}

/// `provmode_startup`.
#[pyfunction]
#[pyo3(name = "provmode_startup", signature = (cfg))]
fn provmode_startup_py(cfg: Bound<'_, PyAny>) -> PyResult<bool> {
    provmode_startup_inner(cfg).map_err(crate::error)
}

fn provmode_state_inner(status: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let status: serde_json::Value = crate::pyconv::FromPy::from_py(&status)?;
    let out = port::provmode_state(status)?;
    Ok(out)
}

/// `provmode_state`.
#[pyfunction]
#[pyo3(name = "provmode_state", signature = (status))]
fn provmode_state_py(py: Python<'_>, status: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    provmode_state_inner(status)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn management_radio_up_inner(status: Bound<'_, PyAny>) -> Result<bool, String> {
    let status: serde_json::Value = crate::pyconv::FromPy::from_py(&status)?;
    let out = port::management_radio_up(status)?;
    Ok(out)
}

/// `management_radio_up`.
#[pyfunction]
#[pyo3(name = "management_radio_up", signature = (status))]
fn management_radio_up_py(status: Bound<'_, PyAny>) -> PyResult<bool> {
    management_radio_up_inner(status).map_err(crate::error)
}

fn accounts_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::accounts(cfg)?;
    Ok(out)
}

/// `accounts`.
#[pyfunction]
#[pyo3(name = "accounts", signature = (cfg))]
fn accounts_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    accounts_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn v6_password_verdict_inner(password: String, username: String) -> Result<String, String> {
    let out = port::v6_password_verdict(password, username)?;
    Ok(out)
}

/// `v6_password_verdict`.
#[pyfunction]
#[pyo3(name = "v6_password_verdict", signature = (password, username))]
fn v6_password_verdict_py(
    #[pyo3(from_py_with = crate::py_str::one_password)] password: String,
    #[pyo3(from_py_with = crate::py_str::one_username)] username: String,
) -> PyResult<String> {
    v6_password_verdict_inner(password, username).map_err(crate::error)
}

fn v6_password_problem_inner(new: String, username: String) -> Result<Option<String>, String> {
    let out = port::v6_password_problem(new, username)?;
    Ok(out)
}

/// `v6_password_problem`.
#[pyfunction]
#[pyo3(name = "v6_password_problem", signature = (new, username))]
fn v6_password_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_new)] new: String,
    #[pyo3(from_py_with = crate::py_str::one_username)] username: String,
) -> PyResult<Option<String>> {
    v6_password_problem_inner(new, username).map_err(crate::error)
}

fn v6_username_problem_inner(name: String) -> Result<Option<String>, String> {
    let out = port::v6_username_problem(name)?;
    Ok(out)
}

/// `v6_username_problem`.
#[pyfunction]
#[pyo3(name = "v6_username_problem", signature = (name))]
fn v6_username_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_name)] name: String,
) -> PyResult<Option<String>> {
    v6_username_problem_inner(name).map_err(crate::error)
}

fn setup_username_problem_inner(name: String) -> Result<Option<String>, String> {
    let out = port::setup_username_problem(name)?;
    Ok(out)
}

/// `setup_username_problem`.
#[pyfunction]
#[pyo3(name = "setup_username_problem", signature = (name))]
fn setup_username_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_name)] name: String,
) -> PyResult<Option<String>> {
    setup_username_problem_inner(name).map_err(crate::error)
}

fn admin_name_problem_inner(name: String, acc: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let acc: serde_json::Value = crate::pyconv::FromPy::from_py(&acc)?;
    let out = port::admin_name_problem(name, acc)?;
    Ok(out)
}

/// `admin_name_problem`.
#[pyfunction]
#[pyo3(name = "admin_name_problem", signature = (name, acc))]
fn admin_name_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_name)] name: String,
    acc: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    admin_name_problem_inner(name, acc).map_err(crate::error)
}

fn ro_name_problem_inner(name: String, acc: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let acc: serde_json::Value = crate::pyconv::FromPy::from_py(&acc)?;
    let out = port::ro_name_problem(name, acc)?;
    Ok(out)
}

/// `ro_name_problem`.
#[pyfunction]
#[pyo3(name = "ro_name_problem", signature = (name, acc))]
fn ro_name_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_name)] name: String,
    acc: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    ro_name_problem_inner(name, acc).map_err(crate::error)
}

fn plan_accounts_inner(acc: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let acc: serde_json::Value = crate::pyconv::FromPy::from_py(&acc)?;
    let out = port::plan_accounts(acc)?;
    Ok(out)
}

/// `plan_accounts`.
#[pyfunction]
#[pyo3(name = "plan_accounts", signature = (acc))]
fn plan_accounts_py(py: Python<'_>, acc: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_accounts_inner(acc)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn ro_password_problem_inner(new: String) -> Result<Option<String>, String> {
    let out = port::ro_password_problem(new)?;
    Ok(out)
}

/// `ro_password_problem`.
#[pyfunction]
#[pyo3(name = "ro_password_problem", signature = (new))]
fn ro_password_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_new)] new: String,
) -> PyResult<Option<String>> {
    ro_password_problem_inner(new).map_err(crate::error)
}

fn location_offered_inner(board: Bound<'_, PyAny>) -> Result<bool, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::location_offered(board)?;
    Ok(out)
}

/// `location_offered`.
#[pyfunction]
#[pyo3(name = "location_offered", signature = (board))]
fn location_offered_py(board: Bound<'_, PyAny>) -> PyResult<bool> {
    location_offered_inner(board).map_err(crate::error)
}

fn location_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::location(cfg)?;
    Ok(out)
}

/// `location`.
#[pyfunction]
#[pyo3(name = "location", signature = (cfg))]
fn location_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    location_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn location_problem_inner(
    field: String,
    value: Bound<'_, PyAny>,
) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::location_problem(field, value)?;
    Ok(out)
}

/// `location_problem`.
#[pyfunction]
#[pyo3(name = "location_problem", signature = (field, value))]
fn location_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_field)] field: String,
    value: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    location_problem_inner(field, value).map_err(crate::error)
}

fn plan_location_inner(loc: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let loc: serde_json::Value = crate::pyconv::FromPy::from_py(&loc)?;
    let out = port::plan_location(loc)?;
    Ok(out)
}

/// `plan_location`.
#[pyfunction]
#[pyo3(name = "plan_location", signature = (loc))]
fn plan_location_py(py: Python<'_>, loc: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_location_inner(loc)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn imperial_inner(country: Option<i64>) -> Result<bool, String> {
    let out = port::imperial(country)?;
    Ok(out)
}

/// `imperial`.
#[pyfunction]
#[pyo3(name = "imperial", signature = (country))]
fn imperial_py(country: Option<i64>) -> PyResult<bool> {
    imperial_inner(country).map_err(crate::error)
}

fn height_shown_inner(meters: String, feet: bool) -> Result<String, String> {
    let out = port::height_shown(meters, feet)?;
    Ok(out)
}

/// `height_shown`.
#[pyfunction]
#[pyo3(name = "height_shown", signature = (meters, feet))]
fn height_shown_py(
    #[pyo3(from_py_with = crate::py_str::one_meters)] meters: String,
    feet: bool,
) -> PyResult<String> {
    height_shown_inner(meters, feet).map_err(crate::error)
}

fn height_saved_inner(text: String, feet: bool) -> Result<String, String> {
    let out = port::height_saved(text, feet)?;
    Ok(out)
}

/// `height_saved`.
#[pyfunction]
#[pyo3(name = "height_saved", signature = (text, feet))]
fn height_saved_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
    feet: bool,
) -> PyResult<String> {
    height_saved_inner(text, feet).map_err(crate::error)
}

#[cfg(feature = "python-module")]
#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let _ = crate::NATIVE.set(m.py(), m.clone().unbind());
    m.add_function(wrap_pyfunction!(crate::unpickled_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::replay_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::device_name_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::device_name_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::device_name_updates_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::time_zones_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::zone_label_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::zone_short_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::date_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::startup_date_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::date_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_date_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::reset_wait_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::support_filename_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::backup_filename_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::backup_config_part_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::backup_kind_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::password_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::airview_offered_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::device_switches_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::switch_on_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ui_language_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::language_name_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::tdd_reporting_offered_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::tdd_reporting_editable_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::tdd_reporting_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::management_radio_offered_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::provmode_startup_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::provmode_state_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::management_radio_up_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::accounts_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::v6_password_verdict_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::v6_password_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::v6_username_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::setup_username_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::admin_name_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ro_name_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_accounts_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ro_password_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::location_offered_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::location_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::location_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_location_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::imperial_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::height_shown_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::height_saved_py, m)?)?;
    Ok(())
}
