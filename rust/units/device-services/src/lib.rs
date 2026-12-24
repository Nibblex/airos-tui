//! Python bindings for `airos_tui/device/services.py`: generated from the signatures in `port.rs` by rust-anything.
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

    pub fn one_field(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "field")
    }

    pub fn one_fw(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "fw")
    }

    pub fn one_key(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "key")
    }

    pub fn one_service(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "service")
    }

    pub fn one_text(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "text")
    }

    pub fn optional_flavor(obj: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        optional(obj, "flavor")
    }
}

fn services_offered_inner(flavor: Option<String>, board: Bound<'_, PyAny>) -> Result<bool, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::services_offered(flavor, board)?;
    Ok(out)
}

/// `services_offered`.
#[pyfunction]
#[pyo3(name = "services_offered", signature = (flavor, board))]
fn services_offered_py(
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
    board: Bound<'_, PyAny>,
) -> PyResult<bool> {
    services_offered_inner(flavor, board).map_err(crate::error)
}

fn discovery_settings_inner(
    cfg: Bound<'_, PyAny>,
    flavor: Option<String>,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::discovery_settings(cfg, flavor)?;
    Ok(out)
}

/// `discovery_settings`.
#[pyfunction]
#[pyo3(name = "discovery_settings", signature = (cfg, flavor))]
fn discovery_settings_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
) -> PyResult<Py<PyAny>> {
    discovery_settings_inner(cfg, flavor)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn dmz_mgmt_exceptions_inner(
    cfg: Bound<'_, PyAny>,
    flavor: Option<String>,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::dmz_mgmt_exceptions(cfg, flavor)?;
    Ok(out)
}

/// `dmz_mgmt_exceptions`.
#[pyfunction]
#[pyo3(name = "dmz_mgmt_exceptions", signature = (cfg, flavor))]
fn dmz_mgmt_exceptions_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
) -> PyResult<Py<PyAny>> {
    dmz_mgmt_exceptions_inner(cfg, flavor)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn lldp_offered_inner(
    flavor: Option<String>,
    fw: String,
    cfg: Bound<'_, PyAny>,
) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::lldp_offered(flavor, fw, cfg)?;
    Ok(out)
}

/// `lldp_offered`.
#[pyfunction]
#[pyo3(name = "lldp_offered", signature = (flavor, fw, cfg))]
fn lldp_offered_py(
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
    #[pyo3(from_py_with = crate::py_str::one_fw)] fw: String,
    cfg: Bound<'_, PyAny>,
) -> PyResult<bool> {
    lldp_offered_inner(flavor, fw, cfg).map_err(crate::error)
}

fn lldp_enabled_inner(cfg: Bound<'_, PyAny>) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::lldp_enabled(cfg)?;
    Ok(out)
}

/// `lldp_enabled`.
#[pyfunction]
#[pyo3(name = "lldp_enabled", signature = (cfg))]
fn lldp_enabled_py(cfg: Bound<'_, PyAny>) -> PyResult<bool> {
    lldp_enabled_inner(cfg).map_err(crate::error)
}

fn unms_key_inner(cfg: Bound<'_, PyAny>) -> Result<String, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::unms_key(cfg)?;
    Ok(out)
}

/// `unms_key`.
#[pyfunction]
#[pyo3(name = "unms_key", signature = (cfg))]
fn unms_key_py(cfg: Bound<'_, PyAny>) -> PyResult<String> {
    unms_key_inner(cfg).map_err(crate::error)
}

fn unms_on_inner(cfg: Bound<'_, PyAny>) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::unms_on(cfg)?;
    Ok(out)
}

/// `unms_on`.
#[pyfunction]
#[pyo3(name = "unms_on", signature = (cfg))]
fn unms_on_py(cfg: Bound<'_, PyAny>) -> PyResult<bool> {
    unms_on_inner(cfg).map_err(crate::error)
}

fn unms_key_shown_inner(key: String) -> Result<String, String> {
    let out = port::unms_key_shown(key)?;
    Ok(out)
}

/// `unms_key_shown`.
#[pyfunction]
#[pyo3(name = "unms_key_shown", signature = (key))]
fn unms_key_shown_py(
    #[pyo3(from_py_with = crate::py_str::one_key)] key: String,
) -> PyResult<String> {
    unms_key_shown_inner(key).map_err(crate::error)
}

fn unms_key_problem_inner(key: String) -> Result<Option<String>, String> {
    let out = port::unms_key_problem(key)?;
    Ok(out)
}

/// `unms_key_problem`.
#[pyfunction]
#[pyo3(name = "unms_key_problem", signature = (key))]
fn unms_key_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_key)] key: String,
) -> PyResult<Option<String>> {
    unms_key_problem_inner(key).map_err(crate::error)
}

fn unms_state_inner(status: Bound<'_, PyAny>) -> Result<String, String> {
    let status: serde_json::Value = crate::pyconv::FromPy::from_py(&status)?;
    let out = port::unms_state(status)?;
    Ok(out)
}

/// `unms_state`.
#[pyfunction]
#[pyo3(name = "unms_state", signature = (status))]
fn unms_state_py(status: Bound<'_, PyAny>) -> PyResult<String> {
    unms_state_inner(status).map_err(crate::error)
}

fn watchdog_settings_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::watchdog_settings(cfg)?;
    Ok(out)
}

/// `watchdog_settings`.
#[pyfunction]
#[pyo3(name = "watchdog_settings", signature = (cfg))]
fn watchdog_settings_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    watchdog_settings_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn watchdog_problem_inner(
    field: String,
    value: Bound<'_, PyAny>,
) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::watchdog_problem(field, value)?;
    Ok(out)
}

/// `watchdog_problem`.
#[pyfunction]
#[pyo3(name = "watchdog_problem", signature = (field, value))]
fn watchdog_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_field)] field: String,
    value: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    watchdog_problem_inner(field, value).map_err(crate::error)
}

fn plan_watchdog_inner(ws: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let ws: serde_json::Value = crate::pyconv::FromPy::from_py(&ws)?;
    let out = port::plan_watchdog(ws)?;
    Ok(out)
}

/// `plan_watchdog`.
#[pyfunction]
#[pyo3(name = "plan_watchdog", signature = (ws))]
fn plan_watchdog_py(py: Python<'_>, ws: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_watchdog_inner(ws)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn access_offered_inner(
    flavor: Option<String>,
    board: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::access_offered(flavor, board)?;
    Ok(out)
}

/// `access_offered`.
#[pyfunction]
#[pyo3(name = "access_offered", signature = (flavor, board))]
fn access_offered_py(
    py: Python<'_>,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
    board: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    access_offered_inner(flavor, board)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn snmp_settings_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::snmp_settings(cfg)?;
    Ok(out)
}

/// `snmp_settings`.
#[pyfunction]
#[pyo3(name = "snmp_settings", signature = (cfg))]
fn snmp_settings_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    snmp_settings_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn snmp_problem_inner(field: String, value: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::snmp_problem(field, value)?;
    Ok(out)
}

/// `snmp_problem`.
#[pyfunction]
#[pyo3(name = "snmp_problem", signature = (field, value))]
fn snmp_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_field)] field: String,
    value: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    snmp_problem_inner(field, value).map_err(crate::error)
}

fn plan_snmp_inner(s: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let s: serde_json::Value = crate::pyconv::FromPy::from_py(&s)?;
    let out = port::plan_snmp(s)?;
    Ok(out)
}

/// `plan_snmp`.
#[pyfunction]
#[pyo3(name = "plan_snmp", signature = (s))]
fn plan_snmp_py(py: Python<'_>, s: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_snmp_inner(s)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn web_settings_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::web_settings(cfg)?;
    Ok(out)
}

/// `web_settings`.
#[pyfunction]
#[pyo3(name = "web_settings", signature = (cfg))]
fn web_settings_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    web_settings_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn plan_web_inner(ws: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let ws: serde_json::Value = crate::pyconv::FromPy::from_py(&ws)?;
    let out = port::plan_web(ws)?;
    Ok(out)
}

/// `plan_web`.
#[pyfunction]
#[pyo3(name = "plan_web", signature = (ws))]
fn plan_web_py(py: Python<'_>, ws: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_web_inner(ws)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn web_endpoint_inner(ws: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let ws: serde_json::Value = crate::pyconv::FromPy::from_py(&ws)?;
    let out = port::web_endpoint(ws)?;
    Ok(out)
}

/// `web_endpoint`.
#[pyfunction]
#[pyo3(name = "web_endpoint", signature = (ws))]
fn web_endpoint_py(py: Python<'_>, ws: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    web_endpoint_inner(ws)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn ssh_settings_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::ssh_settings(cfg)?;
    Ok(out)
}

/// `ssh_settings`.
#[pyfunction]
#[pyo3(name = "ssh_settings", signature = (cfg))]
fn ssh_settings_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    ssh_settings_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn plan_ssh_inner(s: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let s: serde_json::Value = crate::pyconv::FromPy::from_py(&s)?;
    let out = port::plan_ssh(s)?;
    Ok(out)
}

/// `plan_ssh`.
#[pyfunction]
#[pyo3(name = "plan_ssh", signature = (s))]
fn plan_ssh_py(py: Python<'_>, s: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_ssh_inner(s)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn ssh_keys_inner(cfg: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::ssh_keys(cfg)?;
    Ok(out)
}

/// `ssh_keys`.
#[pyfunction]
#[pyo3(name = "ssh_keys", signature = (cfg))]
fn ssh_keys_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    ssh_keys_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn parse_ssh_keys_inner(text: String) -> Result<Option<Vec<serde_json::Value>>, String> {
    let out = port::parse_ssh_keys(text)?;
    Ok(out)
}

/// `parse_ssh_keys`.
#[pyfunction]
#[pyo3(name = "parse_ssh_keys", signature = (text))]
fn parse_ssh_keys_py(
    py: Python<'_>,
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<Py<PyAny>> {
    parse_ssh_keys_inner(text)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn add_ssh_keys_inner(
    keys: Bound<'_, PyAny>,
    new: Bound<'_, PyAny>,
) -> Result<Vec<serde_json::Value>, String> {
    let keys: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&keys)?;
    let new: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&new)?;
    let out = port::add_ssh_keys(keys, new)?;
    Ok(out)
}

/// `add_ssh_keys`.
#[pyfunction]
#[pyo3(name = "add_ssh_keys", signature = (keys, new))]
fn add_ssh_keys_py(
    py: Python<'_>,
    keys: Bound<'_, PyAny>,
    new: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    add_ssh_keys_inner(keys, new)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn ssh_key_shown_inner(key: Bound<'_, PyAny>) -> Result<String, String> {
    let key: serde_json::Value = crate::pyconv::FromPy::from_py(&key)?;
    let out = port::ssh_key_shown(key)?;
    Ok(out)
}

/// `ssh_key_shown`.
#[pyfunction]
#[pyo3(name = "ssh_key_shown", signature = (key))]
fn ssh_key_shown_py(key: Bound<'_, PyAny>) -> PyResult<String> {
    ssh_key_shown_inner(key).map_err(crate::error)
}

fn telnet_settings_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::telnet_settings(cfg)?;
    Ok(out)
}

/// `telnet_settings`.
#[pyfunction]
#[pyo3(name = "telnet_settings", signature = (cfg))]
fn telnet_settings_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    telnet_settings_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn plan_telnet_inner(s: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let s: serde_json::Value = crate::pyconv::FromPy::from_py(&s)?;
    let out = port::plan_telnet(s)?;
    Ok(out)
}

/// `plan_telnet`.
#[pyfunction]
#[pyo3(name = "plan_telnet", signature = (s))]
fn plan_telnet_py(py: Python<'_>, s: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_telnet_inner(s)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn syslog_settings_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::syslog_settings(cfg)?;
    Ok(out)
}

/// `syslog_settings`.
#[pyfunction]
#[pyo3(name = "syslog_settings", signature = (cfg))]
fn syslog_settings_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    syslog_settings_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn syslog_problem_inner(field: String, value: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::syslog_problem(field, value)?;
    Ok(out)
}

/// `syslog_problem`.
#[pyfunction]
#[pyo3(name = "syslog_problem", signature = (field, value))]
fn syslog_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_field)] field: String,
    value: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    syslog_problem_inner(field, value).map_err(crate::error)
}

fn plan_syslog_inner(s: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let s: serde_json::Value = crate::pyconv::FromPy::from_py(&s)?;
    let out = port::plan_syslog(s)?;
    Ok(out)
}

/// `plan_syslog`.
#[pyfunction]
#[pyo3(name = "plan_syslog", signature = (s))]
fn plan_syslog_py(py: Python<'_>, s: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    plan_syslog_inner(s)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn service_port_inner(text: String) -> Result<String, String> {
    let out = port::service_port(text)?;
    Ok(out)
}

/// `service_port`.
#[pyfunction]
#[pyo3(name = "service_port", signature = (text))]
fn service_port_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<String> {
    service_port_inner(text).map_err(crate::error)
}

fn service_port_problem_inner(
    service: String,
    field: String,
    value: Bound<'_, PyAny>,
    cfg: Bound<'_, PyAny>,
) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::service_port_problem(service, field, value, cfg)?;
    Ok(out)
}

/// `service_port_problem`.
#[pyfunction]
#[pyo3(name = "service_port_problem", signature = (service, field, value, cfg))]
fn service_port_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_service)] service: String,
    #[pyo3(from_py_with = crate::py_str::one_field)] field: String,
    value: Bound<'_, PyAny>,
    cfg: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    service_port_problem_inner(service, field, value, cfg).map_err(crate::error)
}

#[cfg(feature = "python-module")]
#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let _ = crate::NATIVE.set(m.py(), m.clone().unbind());
    m.add_function(wrap_pyfunction!(crate::unpickled_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::replay_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::services_offered_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::discovery_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::dmz_mgmt_exceptions_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::lldp_offered_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::lldp_enabled_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::unms_key_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::unms_on_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::unms_key_shown_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::unms_key_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::unms_state_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::watchdog_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::watchdog_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_watchdog_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::access_offered_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::snmp_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::snmp_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_snmp_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::web_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_web_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::web_endpoint_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ssh_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_ssh_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ssh_keys_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::parse_ssh_keys_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::add_ssh_keys_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ssh_key_shown_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::telnet_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_telnet_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::syslog_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::syslog_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_syslog_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::service_port_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::service_port_problem_py, m)?)?;
    Ok(())
}
