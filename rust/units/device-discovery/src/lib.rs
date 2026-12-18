//! Python bindings for `airos_tui/device/discovery.py`: generated from the signatures in `port.rs` by rust-anything.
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

    pub fn one_arp_mac(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "arp_mac")
    }

    pub fn one_fw(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "fw")
    }

    pub fn one_iface(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "iface")
    }

    pub fn one_ip(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "ip")
    }

    pub fn one_location(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "location")
    }

    pub fn one_mac(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "mac")
    }

    pub fn one_src(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "src")
    }

    pub fn one_target(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "target")
    }

    pub fn one_text(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "text")
    }
}

fn norm_mac_inner(mac: String) -> Result<String, String> {
    let out = port::norm_mac(mac)?;
    Ok(out)
}

/// `norm_mac`.
#[pyfunction]
#[pyo3(name = "norm_mac", signature = (mac))]
fn norm_mac_py(#[pyo3(from_py_with = crate::py_str::one_mac)] mac: String) -> PyResult<String> {
    norm_mac_inner(mac).map_err(crate::error)
}

fn _ip_key_inner(ip: String) -> Result<serde_json::Value, String> {
    let out = port::_ip_key(ip)?;
    Ok(out)
}

/// `_ip_key`.
#[pyfunction]
#[pyo3(name = "_ip_key", signature = (ip))]
fn _ip_key_py(
    py: Python<'_>,
    #[pyo3(from_py_with = crate::py_str::one_ip)] ip: String,
) -> PyResult<Py<PyAny>> {
    _ip_key_inner(ip)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn airos_version_inner(fw: String) -> Result<String, String> {
    let out = port::airos_version(fw)?;
    Ok(out)
}

/// `airos_version`.
#[pyfunction]
#[pyo3(name = "airos_version", signature = (fw))]
fn airos_version_py(#[pyo3(from_py_with = crate::py_str::one_fw)] fw: String) -> PyResult<String> {
    airos_version_inner(fw).map_err(crate::error)
}

fn parse_discovery_inner(
    data: Bound<'_, PyAny>,
    src: String,
) -> Result<Option<serde_json::Value>, String> {
    let data: Vec<u8> = crate::pyconv::FromPy::from_py(&data)?;
    let out = port::parse_discovery(data, src)?;
    Ok(out)
}

/// `parse_discovery`.
#[pyfunction]
#[pyo3(name = "parse_discovery", signature = (data, src))]
fn parse_discovery_py(
    py: Python<'_>,
    data: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_src)] src: String,
) -> PyResult<Py<PyAny>> {
    parse_discovery_inner(data, src)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn _local_iface_for_inner(ip: String, ifaces: Bound<'_, PyAny>) -> Result<String, String> {
    let ifaces: serde_json::Value = crate::pyconv::FromPy::from_py(&ifaces)?;
    let out = port::_local_iface_for(ip, ifaces)?;
    Ok(out)
}

/// `_local_iface_for`.
#[pyfunction]
#[pyo3(name = "_local_iface_for", signature = (ip, ifaces))]
fn _local_iface_for_py(
    #[pyo3(from_py_with = crate::py_str::one_ip)] ip: String,
    ifaces: Bound<'_, PyAny>,
) -> PyResult<String> {
    _local_iface_for_inner(ip, ifaces).map_err(crate::error)
}

fn probe_plan_inner(target: String, ifaces: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let ifaces: serde_json::Value = crate::pyconv::FromPy::from_py(&ifaces)?;
    let out = port::probe_plan(target, ifaces)?;
    Ok(out)
}

/// `probe_plan`.
#[pyfunction]
#[pyo3(name = "probe_plan", signature = (target, ifaces))]
fn probe_plan_py(
    py: Python<'_>,
    #[pyo3(from_py_with = crate::py_str::one_target)] target: String,
    ifaces: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    probe_plan_inner(target, ifaces)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn discovery_host_inner(text: String) -> Result<Option<String>, String> {
    let out = port::discovery_host(text)?;
    Ok(out)
}

/// `discovery_host`.
#[pyfunction]
#[pyo3(name = "discovery_host", signature = (text))]
fn discovery_host_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<Option<String>> {
    discovery_host_inner(text).map_err(crate::error)
}

fn parse_lldp_inner(
    data: Bound<'_, PyAny>,
    src: Bound<'_, PyAny>,
) -> Result<Option<serde_json::Value>, String> {
    let data: Vec<u8> = crate::pyconv::FromPy::from_py(&data)?;
    let src: Vec<u8> = crate::pyconv::FromPy::from_py(&src)?;
    let out = port::parse_lldp(data, src)?;
    Ok(out)
}

/// `parse_lldp`.
#[pyfunction]
#[pyo3(name = "parse_lldp", signature = (data, src))]
fn parse_lldp_py(
    py: Python<'_>,
    data: Bound<'_, PyAny>,
    src: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    parse_lldp_inner(data, src)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn parse_cdp_inner(
    data: Bound<'_, PyAny>,
    src: Bound<'_, PyAny>,
) -> Result<Option<serde_json::Value>, String> {
    let data: Vec<u8> = crate::pyconv::FromPy::from_py(&data)?;
    let src: Vec<u8> = crate::pyconv::FromPy::from_py(&src)?;
    let out = port::parse_cdp(data, src)?;
    Ok(out)
}

/// `parse_cdp`.
#[pyfunction]
#[pyo3(name = "parse_cdp", signature = (data, src))]
fn parse_cdp_py(
    py: Python<'_>,
    data: Bound<'_, PyAny>,
    src: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    parse_cdp_inner(data, src)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn parse_neighbor_frame_inner(
    frame: Bound<'_, PyAny>,
) -> Result<Option<serde_json::Value>, String> {
    let frame: Vec<u8> = crate::pyconv::FromPy::from_py(&frame)?;
    let out = port::parse_neighbor_frame(frame)?;
    Ok(out)
}

/// `parse_neighbor_frame`.
#[pyfunction]
#[pyo3(name = "parse_neighbor_frame", signature = (frame))]
fn parse_neighbor_frame_py(py: Python<'_>, frame: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    parse_neighbor_frame_inner(frame)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn merge_neighbors_inner(
    found: Bound<'_, PyAny>,
    heard: Bound<'_, PyAny>,
) -> Result<Vec<serde_json::Value>, String> {
    let found: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&found)?;
    let heard: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&heard)?;
    let out = port::merge_neighbors(found, heard)?;
    Ok(out)
}

/// `merge_neighbors`.
#[pyfunction]
#[pyo3(name = "merge_neighbors", signature = (found, heard))]
fn merge_neighbors_py(
    py: Python<'_>,
    found: Bound<'_, PyAny>,
    heard: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    merge_neighbors_inner(found, heard)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn protocols_label_inner(d: Bound<'_, PyAny>) -> Result<String, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::protocols_label(d)?;
    Ok(out)
}

/// `protocols_label`.
#[pyfunction]
#[pyo3(name = "protocols_label", signature = (d))]
fn protocols_label_py(d: Bound<'_, PyAny>) -> PyResult<String> {
    protocols_label_inner(d).map_err(crate::error)
}

fn _setup_warning_inner(d: Bound<'_, PyAny>) -> Result<String, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::_setup_warning(d)?;
    Ok(out)
}

/// `_setup_warning`.
#[pyfunction]
#[pyo3(name = "_setup_warning", signature = (d))]
fn _setup_warning_py(d: Bound<'_, PyAny>) -> PyResult<String> {
    _setup_warning_inner(d).map_err(crate::error)
}

fn discovery_line_inner(d: Bound<'_, PyAny>, marked: bool) -> Result<String, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::discovery_line(d, marked)?;
    Ok(out)
}

/// `discovery_line`.
#[pyfunction]
#[pyo3(name = "discovery_line", signature = (d, marked=false))]
fn discovery_line_py(d: Bound<'_, PyAny>, marked: bool) -> PyResult<String> {
    discovery_line_inner(d, marked).map_err(crate::error)
}

fn setup_legend_inner(found: Bound<'_, PyAny>) -> Result<String, String> {
    let found: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&found)?;
    let out = port::setup_legend(found)?;
    Ok(out)
}

/// `setup_legend`.
#[pyfunction]
#[pyo3(name = "setup_legend", signature = (found))]
fn setup_legend_py(found: Bound<'_, PyAny>) -> PyResult<String> {
    setup_legend_inner(found).map_err(crate::error)
}

fn format_discovered_inner(d: Bound<'_, PyAny>) -> Result<String, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::format_discovered(d)?;
    Ok(out)
}

/// `format_discovered`.
#[pyfunction]
#[pyo3(name = "format_discovered", signature = (d))]
fn format_discovered_py(d: Bound<'_, PyAny>) -> PyResult<String> {
    format_discovered_inner(d).map_err(crate::error)
}

fn discovery_json_inner(d: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::discovery_json(d)?;
    Ok(out)
}

/// `discovery_json`.
#[pyfunction]
#[pyo3(name = "discovery_json", signature = (d))]
fn discovery_json_py(py: Python<'_>, d: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    discovery_json_inner(d)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn discovery_table_inner(found: Bound<'_, PyAny>) -> Result<String, String> {
    let found: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&found)?;
    let out = port::discovery_table(found)?;
    Ok(out)
}

/// `discovery_table`.
#[pyfunction]
#[pyo3(name = "discovery_table", signature = (found))]
fn discovery_table_py(found: Bound<'_, PyAny>) -> PyResult<String> {
    discovery_table_inner(found).map_err(crate::error)
}

fn is_airos_inner(d: Bound<'_, PyAny>) -> Result<bool, String> {
    let d: serde_json::Value = crate::pyconv::FromPy::from_py(&d)?;
    let out = port::is_airos(d)?;
    Ok(out)
}

/// `is_airos`.
#[pyfunction]
#[pyo3(name = "is_airos", signature = (d))]
fn is_airos_py(d: Bound<'_, PyAny>) -> PyResult<bool> {
    is_airos_inner(d).map_err(crate::error)
}

fn airos_only_inner(found: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let found: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&found)?;
    let out = port::airos_only(found)?;
    Ok(out)
}

/// `airos_only`.
#[pyfunction]
#[pyo3(name = "airos_only", signature = (found))]
fn airos_only_py(py: Python<'_>, found: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    airos_only_inner(found)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn parse_ports_inner(text: String) -> Result<Vec<i64>, String> {
    let out = port::parse_ports(text)?;
    Ok(out)
}

/// `parse_ports`.
#[pyfunction]
#[pyo3(name = "parse_ports", signature = (text))]
fn parse_ports_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<Vec<i64>> {
    parse_ports_inner(text).map_err(crate::error)
}

fn _https_port_inner(ip: String, status: i64, location: String) -> Result<Option<i64>, String> {
    let out = port::_https_port(ip, status, location)?;
    Ok(out)
}

/// `_https_port`.
#[pyfunction]
#[pyo3(name = "_https_port", signature = (ip, status, location))]
fn _https_port_py(
    #[pyo3(from_py_with = crate::py_str::one_ip)] ip: String,
    status: i64,
    #[pyo3(from_py_with = crate::py_str::one_location)] location: String,
) -> PyResult<Option<i64>> {
    _https_port_inner(ip, status, location).map_err(crate::error)
}

fn _active_entry_inner(
    ip: String,
    iface: String,
    web: Bound<'_, PyAny>,
    arp_mac: String,
) -> Result<serde_json::Value, String> {
    let web: serde_json::Value = crate::pyconv::FromPy::from_py(&web)?;
    let out = port::_active_entry(ip, iface, web, arp_mac)?;
    Ok(out)
}

/// `_active_entry`.
#[pyfunction]
#[pyo3(name = "_active_entry", signature = (ip, iface, web, arp_mac))]
fn _active_entry_py(
    py: Python<'_>,
    #[pyo3(from_py_with = crate::py_str::one_ip)] ip: String,
    #[pyo3(from_py_with = crate::py_str::one_iface)] iface: String,
    web: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_arp_mac)] arp_mac: String,
) -> PyResult<Py<PyAny>> {
    _active_entry_inner(ip, iface, web, arp_mac)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn merge_active_inner(
    found: Bound<'_, PyAny>,
    active: Bound<'_, PyAny>,
) -> Result<Vec<serde_json::Value>, String> {
    let found: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&found)?;
    let active: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&active)?;
    let out = port::merge_active(found, active)?;
    Ok(out)
}

/// `merge_active`.
#[pyfunction]
#[pyo3(name = "merge_active", signature = (found, active))]
fn merge_active_py(
    py: Python<'_>,
    found: Bound<'_, PyAny>,
    active: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    merge_active_inner(found, active)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

#[cfg(feature = "python-module")]
#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let _ = crate::NATIVE.set(m.py(), m.clone().unbind());
    m.add_function(wrap_pyfunction!(crate::unpickled_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::replay_error, m)?)?;
    m.add_function(wrap_pyfunction!(crate::norm_mac_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_ip_key_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::airos_version_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::parse_discovery_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_local_iface_for_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::probe_plan_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::discovery_host_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::parse_lldp_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::parse_cdp_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::parse_neighbor_frame_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::merge_neighbors_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::protocols_label_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_setup_warning_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::discovery_line_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::setup_legend_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::format_discovered_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::discovery_json_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::discovery_table_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::is_airos_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::airos_only_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::parse_ports_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_https_port_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_active_entry_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::merge_active_py, m)?)?;
    Ok(())
}
