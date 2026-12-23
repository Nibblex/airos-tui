//! Python bindings for `airos_tui/device/tools.py`: generated from the signatures in `port.rs` by rust-anything.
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

    pub fn list_modes(obj: &Bound<'_, PyAny>) -> PyResult<Vec<String>> {
        list(obj, "modes")
    }

    pub fn one_direction(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "direction")
    }

    pub fn one_field(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "field")
    }

    pub fn one_flavor(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "flavor")
    }

    pub fn one_stage(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "stage")
    }

    pub fn one_text(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "text")
    }

    pub fn optional_error(obj: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        optional(obj, "error")
    }

    pub fn optional_mac(obj: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        optional(obj, "mac")
    }
}

fn align_link_inner(
    status: Bound<'_, PyAny>,
    flavor: String,
    mac: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let status: serde_json::Value = crate::pyconv::FromPy::from_py(&status)?;
    let out = port::align_link(status, flavor, mac)?;
    Ok(out)
}

/// `align_link`.
#[pyfunction]
#[pyo3(name = "align_link", signature = (status, flavor, mac=None))]
fn align_link_py(
    py: Python<'_>,
    status: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_flavor)] flavor: String,
    #[pyo3(from_py_with = crate::py_str::optional_mac)] mac: Option<String>,
) -> PyResult<Py<PyAny>> {
    align_link_inner(status, flavor, mac)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn align_text_inner(
    py: Python<'_>,
    link: Option<Bound<'_, PyAny>>,
    best: Bound<'_, PyAny>,
) -> Result<Py<PyAny>, String> {
    let link: Option<serde_json::Value> = match &link {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let mut best: serde_json::Value = crate::pyconv::FromPy::from_py(&best)?;
    let (ret, failure): (Py<PyAny>, Option<String>) = match port::align_text(link, &mut best) {
        Ok(out) => (
            crate::pyconv::ToPy::into_py(out, py).map_err(|e| e.to_string())?,
            None,
        ),
        Err(e) => (py.None(), Some(e)),
    };
    let after: Vec<Py<PyAny>> =
        vec![crate::pyconv::ToPy::into_py(best, py).map_err(|e| e.to_string())?];
    let exception: Py<PyAny> = match failure {
        Some(e) => crate::error(e).into_value(py).into_any(),
        None => py.None(),
    };
    let items = [
        ret,
        pyo3::types::PyList::new(py, after)
            .map_err(|e| e.to_string())?
            .into_any()
            .unbind(),
        pyo3::types::PyString::new(py, "").into_any().unbind(),
        exception,
    ];
    pyo3::types::PyTuple::new(py, items)
        .map(|t| t.into_any().unbind())
        .map_err(|e| e.to_string())
}

/// `align_text`.
#[pyfunction]
#[pyo3(name = "align_text", signature = (link, best))]
fn align_text_py(
    py: Python<'_>,
    link: Option<Bound<'_, PyAny>>,
    best: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    align_text_inner(py, link, best).map_err(crate::error)
}

fn survey_aps_inner(data: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let data: serde_json::Value = crate::pyconv::FromPy::from_py(&data)?;
    let out = port::survey_aps(data)?;
    Ok(out)
}

/// `survey_aps`.
#[pyfunction]
#[pyo3(name = "survey_aps", signature = (data))]
fn survey_aps_py(py: Python<'_>, data: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    survey_aps_inner(data)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn survey_selectable_inner(
    ap: Bound<'_, PyAny>,
    status_chanbw: i64,
    modes: Vec<String>,
) -> Result<bool, String> {
    let ap: serde_json::Value = crate::pyconv::FromPy::from_py(&ap)?;
    let out = port::survey_selectable(ap, status_chanbw, modes)?;
    Ok(out)
}

/// `survey_selectable`.
#[pyfunction]
#[pyo3(name = "survey_selectable", signature = (ap, status_chanbw, modes))]
fn survey_selectable_py(
    ap: Bound<'_, PyAny>,
    status_chanbw: i64,
    #[pyo3(from_py_with = crate::py_str::list_modes)] modes: Vec<String>,
) -> PyResult<bool> {
    survey_selectable_inner(ap, status_chanbw, modes).map_err(crate::error)
}

fn survey_changes_inner(
    ap: Bound<'_, PyAny>,
    st: Bound<'_, PyAny>,
    status_chanbw: i64,
    modes: Vec<String>,
    lock: bool,
) -> Result<serde_json::Value, String> {
    let ap: serde_json::Value = crate::pyconv::FromPy::from_py(&ap)?;
    let st: serde_json::Value = crate::pyconv::FromPy::from_py(&st)?;
    let out = port::survey_changes(ap, st, status_chanbw, modes, lock)?;
    Ok(out)
}

/// `survey_changes`.
#[pyfunction]
#[pyo3(name = "survey_changes", signature = (ap, st, status_chanbw, modes, lock))]
fn survey_changes_py(
    py: Python<'_>,
    ap: Bound<'_, PyAny>,
    st: Bound<'_, PyAny>,
    status_chanbw: i64,
    #[pyo3(from_py_with = crate::py_str::list_modes)] modes: Vec<String>,
    lock: bool,
) -> PyResult<Py<PyAny>> {
    survey_changes_inner(ap, st, status_chanbw, modes, lock)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn survey_frequency_inner(ap: Bound<'_, PyAny>) -> Result<String, String> {
    let ap: serde_json::Value = crate::pyconv::FromPy::from_py(&ap)?;
    let out = port::survey_frequency(ap)?;
    Ok(out)
}

/// `survey_frequency`.
#[pyfunction]
#[pyo3(name = "survey_frequency", signature = (ap))]
fn survey_frequency_py(ap: Bound<'_, PyAny>) -> PyResult<String> {
    survey_frequency_inner(ap).map_err(crate::error)
}

fn found_mode_inner(wmode: Bound<'_, PyAny>) -> Result<String, String> {
    let wmode: serde_json::Value = crate::pyconv::FromPy::from_py(&wmode)?;
    let out = port::found_mode(wmode)?;
    Ok(out)
}

/// `found_mode`.
#[pyfunction]
#[pyo3(name = "found_mode", signature = (wmode))]
fn found_mode_py(wmode: Bound<'_, PyAny>) -> PyResult<String> {
    found_mode_inner(wmode).map_err(crate::error)
}

fn found_addresses_inner(d: Bound<'_, PyAny>) -> Result<Vec<String>, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::found_addresses(d)?;
    Ok(out)
}

/// `found_addresses`.
#[pyfunction]
#[pyo3(name = "found_addresses", signature = (d))]
fn found_addresses_py(d: Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    found_addresses_inner(d).map_err(crate::error)
}

fn merge_found_inner(
    py: Python<'_>,
    found: Bound<'_, PyAny>,
    devices: Bound<'_, PyAny>,
) -> Result<Py<PyAny>, String> {
    let mut found: serde_json::Value = crate::pyconv::FromPy::from_py(&found)?;
    let devices: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&devices)?;
    let (ret, failure): (Py<PyAny>, Option<String>) = match port::merge_found(&mut found, devices) {
        Ok(_) => (py.None(), None),
        Err(e) => (py.None(), Some(e)),
    };
    let after: Vec<Py<PyAny>> =
        vec![crate::pyconv::ToPy::into_py(found, py).map_err(|e| e.to_string())?];
    let exception: Py<PyAny> = match failure {
        Some(e) => crate::error(e).into_value(py).into_any(),
        None => py.None(),
    };
    let items = [
        ret,
        pyo3::types::PyList::new(py, after)
            .map_err(|e| e.to_string())?
            .into_any()
            .unbind(),
        pyo3::types::PyString::new(py, "").into_any().unbind(),
        exception,
    ];
    pyo3::types::PyTuple::new(py, items)
        .map(|t| t.into_any().unbind())
        .map_err(|e| e.to_string())
}

/// `merge_found`.
#[pyfunction]
#[pyo3(name = "merge_found", signature = (found, devices))]
fn merge_found_py(
    py: Python<'_>,
    found: Bound<'_, PyAny>,
    devices: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    merge_found_inner(py, found, devices).map_err(crate::error)
}

fn found_list_inner(found: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let found: serde_json::Value = crate::pyconv::FromPy::from_py(&found)?;
    let out = port::found_list(found)?;
    Ok(out)
}

/// `found_list`.
#[pyfunction]
#[pyo3(name = "found_list", signature = (found))]
fn found_list_py(py: Python<'_>, found: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    found_list_inner(found)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn found_line_inner(d: Bound<'_, PyAny>) -> Result<String, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::found_line(d)?;
    Ok(out)
}

/// `found_line`.
#[pyfunction]
#[pyo3(name = "found_line", signature = (d))]
fn found_line_py(d: Bound<'_, PyAny>) -> PyResult<String> {
    found_line_inner(d).map_err(crate::error)
}

fn format_found_inner(d: Bound<'_, PyAny>) -> Result<String, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::format_found(d)?;
    Ok(out)
}

/// `format_found`.
#[pyfunction]
#[pyo3(name = "format_found", signature = (d))]
fn format_found_py(d: Bound<'_, PyAny>) -> PyResult<String> {
    format_found_inner(d).map_err(crate::error)
}

fn valid_ip_inner(text: String) -> Result<bool, String> {
    let out = port::valid_ip(text)?;
    Ok(out)
}

/// `valid_ip`.
#[pyfunction]
#[pyo3(name = "valid_ip", signature = (text))]
fn valid_ip_py(#[pyo3(from_py_with = crate::py_str::one_text)] text: String) -> PyResult<bool> {
    valid_ip_inner(text).map_err(crate::error)
}

fn ping_problem_inner(field: String, value: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::ping_problem(field, value)?;
    Ok(out)
}

/// `ping_problem`.
#[pyfunction]
#[pyo3(name = "ping_problem", signature = (field, value))]
fn ping_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_field)] field: String,
    value: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    ping_problem_inner(field, value).map_err(crate::error)
}

fn ping_stats_inner(results: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let results: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&results)?;
    let out = port::ping_stats(results)?;
    Ok(out)
}

/// `ping_stats`.
#[pyfunction]
#[pyo3(name = "ping_stats", signature = (results))]
fn ping_stats_py(py: Python<'_>, results: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    ping_stats_inner(results)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn ping_text_inner(results: Bound<'_, PyAny>) -> Result<String, String> {
    let results: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&results)?;
    let out = port::ping_text(results)?;
    Ok(out)
}

/// `ping_text`.
#[pyfunction]
#[pyo3(name = "ping_text", signature = (results))]
fn ping_text_py(results: Bound<'_, PyAny>) -> PyResult<String> {
    ping_text_inner(results).map_err(crate::error)
}

fn trace_problem_inner(value: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::trace_problem(value)?;
    Ok(out)
}

/// `trace_problem`.
#[pyfunction]
#[pyo3(name = "trace_problem", signature = (value))]
fn trace_problem_py(value: Bound<'_, PyAny>) -> PyResult<Option<String>> {
    trace_problem_inner(value).map_err(crate::error)
}

fn trace_row_inner(res: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let res: serde_json::Value = crate::pyconv::FromPy::from_py(&res)?;
    let out = port::trace_row(res)?;
    Ok(out)
}

/// `trace_row`.
#[pyfunction]
#[pyo3(name = "trace_row", signature = (res))]
fn trace_row_py(py: Python<'_>, res: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    trace_row_inner(res)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn trace_text_inner(rows: Bound<'_, PyAny>, error: Option<String>) -> Result<String, String> {
    let rows: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&rows)?;
    let out = port::trace_text(rows, error)?;
    Ok(out)
}

/// `trace_text`.
#[pyfunction]
#[pyo3(name = "trace_text", signature = (rows, error=None))]
fn trace_text_py(
    rows: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::optional_error)] error: Option<String>,
) -> PyResult<String> {
    trace_text_inner(rows, error).map_err(crate::error)
}

fn speedtest_problem_inner(
    field: String,
    value: Bound<'_, PyAny>,
) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::speedtest_problem(field, value)?;
    Ok(out)
}

/// `speedtest_problem`.
#[pyfunction]
#[pyo3(name = "speedtest_problem", signature = (field, value))]
fn speedtest_problem_py(
    #[pyo3(from_py_with = crate::py_str::one_field)] field: String,
    value: Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    speedtest_problem_inner(field, value).map_err(crate::error)
}

fn speedtest_values_inner(
    res: Bound<'_, PyAny>,
    direction: String,
) -> Result<serde_json::Value, String> {
    let res: serde_json::Value = crate::pyconv::FromPy::from_py(&res)?;
    let out = port::speedtest_values(res, direction)?;
    Ok(out)
}

/// `speedtest_values`.
#[pyfunction]
#[pyo3(name = "speedtest_values", signature = (res, direction))]
fn speedtest_values_py(
    py: Python<'_>,
    res: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_direction)] direction: String,
) -> PyResult<Py<PyAny>> {
    speedtest_values_inner(res, direction)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn speedtest_done_inner(res: Bound<'_, PyAny>, duration: i64) -> Result<bool, String> {
    let res: serde_json::Value = crate::pyconv::FromPy::from_py(&res)?;
    let out = port::speedtest_done(res, duration)?;
    Ok(out)
}

/// `speedtest_done`.
#[pyfunction]
#[pyo3(name = "speedtest_done", signature = (res, duration))]
fn speedtest_done_py(res: Bound<'_, PyAny>, duration: i64) -> PyResult<bool> {
    speedtest_done_inner(res, duration).map_err(crate::error)
}

fn ms_to_time_inner(ms: f64) -> Result<String, String> {
    let out = port::ms_to_time(ms)?;
    Ok(out)
}

/// `ms_to_time`.
#[pyfunction]
#[pyo3(name = "ms_to_time", signature = (ms))]
fn ms_to_time_py(ms: f64) -> PyResult<String> {
    ms_to_time_inner(ms).map_err(crate::error)
}

fn speedtest_text_inner(
    v: Bound<'_, PyAny>,
    direction: String,
    ping: Option<f64>,
    stage: String,
    elapsed_ms: f64,
) -> Result<String, String> {
    let v: serde_json::Value = crate::pyconv::FromPy::from_py(&v)?;
    let out = port::speedtest_text(v, direction, ping, stage, elapsed_ms)?;
    Ok(out)
}

/// `speedtest_text`.
#[pyfunction]
#[pyo3(name = "speedtest_text", signature = (v, direction, ping, stage, elapsed_ms))]
fn speedtest_text_py(
    v: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_direction)] direction: String,
    ping: Option<f64>,
    #[pyo3(from_py_with = crate::py_str::one_stage)] stage: String,
    elapsed_ms: f64,
) -> PyResult<String> {
    speedtest_text_inner(v, direction, ping, stage, elapsed_ms).map_err(crate::error)
}

#[cfg(feature = "python-module")]
#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let _ = crate::NATIVE.set(m.py(), m.clone().unbind());
    m.add_function(wrap_pyfunction!(crate::unpickled_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::replay_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::align_link_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::align_text_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::survey_aps_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::survey_selectable_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::survey_changes_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::survey_frequency_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::found_mode_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::found_addresses_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::merge_found_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::found_list_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::found_line_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::format_found_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::valid_ip_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ping_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ping_stats_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ping_text_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::trace_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::trace_row_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::trace_text_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::speedtest_problem_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::speedtest_values_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::speedtest_done_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ms_to_time_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::speedtest_text_py, m)?)?;
    Ok(())
}
