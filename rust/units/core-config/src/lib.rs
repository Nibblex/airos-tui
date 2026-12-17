//! Python bindings for `airos_tui/core/config.py`: generated from the signatures in `port.rs` by rust-anything.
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

    pub fn one_default(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "default")
    }

    pub fn one_key(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "key")
    }

    pub fn one_prefix(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "prefix")
    }

    pub fn one_text(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "text")
    }

    pub fn optional_text(obj: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        optional(obj, "text")
    }
}

fn web_ipv6_ok_inner(text: String) -> Result<bool, String> {
    let out = port::web_ipv6_ok(text)?;
    Ok(out)
}

/// `web_ipv6_ok`.
#[pyfunction]
#[pyo3(name = "web_ipv6_ok", signature = (text))]
fn web_ipv6_ok_py(#[pyo3(from_py_with = crate::py_str::one_text)] text: String) -> PyResult<bool> {
    web_ipv6_ok_inner(text).map_err(crate::error)
}

fn looks_like_cfg_inner(text: String) -> Result<bool, String> {
    let out = port::looks_like_cfg(text)?;
    Ok(out)
}

/// `looks_like_cfg`.
#[pyfunction]
#[pyo3(name = "looks_like_cfg", signature = (text))]
fn looks_like_cfg_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<bool> {
    looks_like_cfg_inner(text).map_err(crate::error)
}

fn _int_inner(value: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::_int(value)?;
    Ok(out)
}

/// `_int`.
#[pyfunction]
#[pyo3(name = "_int", signature = (value))]
fn _int_py(py: Python<'_>, value: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    _int_inner(value)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn _fmt_countdown_inner(seconds: Bound<'_, PyAny>) -> Result<String, String> {
    let seconds: serde_json::Value = crate::pyconv::FromPy::from_py(&seconds)?;
    let out = port::_fmt_countdown(seconds)?;
    Ok(out)
}

/// `_fmt_countdown`.
#[pyfunction]
#[pyo3(name = "_fmt_countdown", signature = (seconds))]
fn _fmt_countdown_py(seconds: Bound<'_, PyAny>) -> PyResult<String> {
    _fmt_countdown_inner(seconds).map_err(crate::error)
}

fn _on_inner(cfg: Bound<'_, PyAny>, key: String) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::_on(cfg, key)?;
    Ok(out)
}

/// `_on`.
#[pyfunction]
#[pyo3(name = "_on", signature = (cfg, key))]
fn _on_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_key)] key: String,
) -> PyResult<bool> {
    _on_inner(cfg, key).map_err(crate::error)
}

fn _indices_inner(cfg: Bound<'_, PyAny>, prefix: String) -> Result<Vec<i64>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::_indices(cfg, prefix)?;
    Ok(out)
}

/// `_indices`.
#[pyfunction]
#[pyo3(name = "_indices", signature = (cfg, prefix))]
fn _indices_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_prefix)] prefix: String,
) -> PyResult<Vec<i64>> {
    _indices_inner(cfg, prefix).map_err(crate::error)
}

fn _next_index_inner(cfg: Bound<'_, PyAny>, prefix: String) -> Result<i64, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::_next_index(cfg, prefix)?;
    Ok(out)
}

/// `_next_index`.
#[pyfunction]
#[pyo3(name = "_next_index", signature = (cfg, prefix))]
fn _next_index_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_prefix)] prefix: String,
) -> PyResult<i64> {
    _next_index_inner(cfg, prefix).map_err(crate::error)
}

fn _has_inner(cfg: Bound<'_, PyAny>, prefix: String) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::_has(cfg, prefix)?;
    Ok(out)
}

/// `_has`.
#[pyfunction]
#[pyo3(name = "_has", signature = (cfg, prefix))]
fn _has_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_prefix)] prefix: String,
) -> PyResult<bool> {
    _has_inner(cfg, prefix).map_err(crate::error)
}

fn _v8_on_inner(cfg: Bound<'_, PyAny>, key: String) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::_v8_on(cfg, key)?;
    Ok(out)
}

/// `_v8_on`.
#[pyfunction]
#[pyo3(name = "_v8_on", signature = (cfg, key))]
fn _v8_on_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_key)] key: String,
) -> PyResult<bool> {
    _v8_on_inner(cfg, key).map_err(crate::error)
}

fn _cfg_def_inner(cfg: Bound<'_, PyAny>, key: String, default: String) -> Result<String, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::_cfg_def(cfg, key, default)?;
    Ok(out)
}

/// `_cfg_def`.
#[pyfunction]
#[pyo3(name = "_cfg_def", signature = (cfg, key, default))]
fn _cfg_def_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_key)] key: String,
    #[pyo3(from_py_with = crate::py_str::one_default)] default: String,
) -> PyResult<String> {
    _cfg_def_inner(cfg, key, default).map_err(crate::error)
}

fn gen3_inner(board: Bound<'_, PyAny>) -> Result<bool, String> {
    let board: serde_json::Value = crate::pyconv::FromPy::from_py(&board)?;
    let out = port::gen3(board)?;
    Ok(out)
}

/// `gen3`.
#[pyfunction]
#[pyo3(name = "gen3", signature = (board))]
fn gen3_py(board: Bound<'_, PyAny>) -> PyResult<bool> {
    gen3_inner(board).map_err(crate::error)
}

fn _freqs_inner(text: Option<String>) -> Result<Vec<i64>, String> {
    let out = port::_freqs(text)?;
    Ok(out)
}

/// `_freqs`.
#[pyfunction]
#[pyo3(name = "_freqs", signature = (text))]
fn _freqs_py(
    #[pyo3(from_py_with = crate::py_str::optional_text)] text: Option<String>,
) -> PyResult<Vec<i64>> {
    _freqs_inner(text).map_err(crate::error)
}

fn _model_bool_inner(cfg: Bound<'_, PyAny>, key: String, default: bool) -> Result<bool, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::_model_bool(cfg, key, default)?;
    Ok(out)
}

/// `_model_bool`.
#[pyfunction]
#[pyo3(name = "_model_bool", signature = (cfg, key, default))]
fn _model_bool_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_key)] key: String,
    default: bool,
) -> PyResult<bool> {
    _model_bool_inner(cfg, key, default).map_err(crate::error)
}

fn is_digits_inner(text: Bound<'_, PyAny>) -> Result<bool, String> {
    let text: serde_json::Value = crate::pyconv::FromPy::from_py(&text)?;
    let out = port::is_digits(text)?;
    Ok(out)
}

/// `is_digits`.
#[pyfunction]
#[pyo3(name = "is_digits", signature = (text))]
fn is_digits_py(text: Bound<'_, PyAny>) -> PyResult<bool> {
    is_digits_inner(text).map_err(crate::error)
}

fn js_round_inner(value: f64) -> Result<i64, String> {
    let out = port::js_round(value)?;
    Ok(out)
}

/// `js_round`.
#[pyfunction]
#[pyo3(name = "js_round", signature = (value))]
fn js_round_py(value: f64) -> PyResult<i64> {
    js_round_inner(value).map_err(crate::error)
}

fn js_to_fixed_inner(value: f64, digits: i64) -> Result<String, String> {
    let out = port::js_to_fixed(value, digits)?;
    Ok(out)
}

/// `js_to_fixed`.
#[pyfunction]
#[pyo3(name = "js_to_fixed", signature = (value, digits))]
fn js_to_fixed_py(value: f64, digits: i64) -> PyResult<String> {
    js_to_fixed_inner(value, digits).map_err(crate::error)
}

fn js_parse_int_inner(value: Bound<'_, PyAny>) -> Result<Option<i64>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::js_parse_int(value)?;
    Ok(out)
}

/// `js_parse_int`.
#[pyfunction]
#[pyo3(name = "js_parse_int", signature = (value))]
fn js_parse_int_py(value: Bound<'_, PyAny>) -> PyResult<Option<i64>> {
    js_parse_int_inner(value).map_err(crate::error)
}

fn js_number_inner(text: String) -> Result<f64, String> {
    let out = port::js_number(text)?;
    Ok(out)
}

/// `js_number`.
#[pyfunction]
#[pyo3(name = "js_number", signature = (text))]
fn js_number_py(#[pyo3(from_py_with = crate::py_str::one_text)] text: String) -> PyResult<f64> {
    js_number_inner(text).map_err(crate::error)
}

fn js_int_like_inner(text: String) -> Result<Option<i64>, String> {
    let out = port::js_int_like(text)?;
    Ok(out)
}

/// `js_int_like`.
#[pyfunction]
#[pyo3(name = "js_int_like", signature = (text))]
fn js_int_like_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<Option<i64>> {
    js_int_like_inner(text).map_err(crate::error)
}

fn port_kind_inner(value: Bound<'_, PyAny>) -> Result<Option<String>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::port_kind(value)?;
    Ok(out)
}

/// `port_kind`.
#[pyfunction]
#[pyo3(name = "port_kind", signature = (value))]
fn port_kind_py(value: Bound<'_, PyAny>) -> PyResult<Option<String>> {
    port_kind_inner(value).map_err(crate::error)
}

fn js_parse_float_inner(value: Bound<'_, PyAny>) -> Result<Option<f64>, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::js_parse_float(value)?;
    Ok(out)
}

/// `js_parse_float`.
#[pyfunction]
#[pyo3(name = "js_parse_float", signature = (value))]
fn js_parse_float_py(value: Bound<'_, PyAny>) -> PyResult<Option<f64>> {
    js_parse_float_inner(value).map_err(crate::error)
}

fn js_str_inner(value: Bound<'_, PyAny>) -> Result<String, String> {
    let value: serde_json::Value = crate::pyconv::FromPy::from_py(&value)?;
    let out = port::js_str(value)?;
    Ok(out)
}

/// `js_str`.
#[pyfunction]
#[pyo3(name = "js_str", signature = (value))]
fn js_str_py(value: Bound<'_, PyAny>) -> PyResult<String> {
    js_str_inner(value).map_err(crate::error)
}

#[cfg(feature = "python-module")]
#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let _ = crate::NATIVE.set(m.py(), m.clone().unbind());
    m.add_function(wrap_pyfunction!(crate::unpickled_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::replay_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::web_ipv6_ok_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::looks_like_cfg_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_int_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_fmt_countdown_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_on_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_indices_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_next_index_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_has_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_v8_on_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_cfg_def_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::gen3_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_freqs_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_model_bool_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::is_digits_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::js_round_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::js_to_fixed_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::js_parse_int_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::js_number_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::js_int_like_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::port_kind_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::js_parse_float_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::js_str_py, m)?)?;
    Ok(())
}
