//! Python bindings for `airos_tui/device/network.py`: generated from the signatures in `port.rs` by rust-anything.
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

    pub fn one_addr(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "addr")
    }

    pub fn one_devname(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "devname")
    }

    pub fn one_dns1(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "dns1")
    }

    pub fn one_dns2(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "dns2")
    }

    pub fn one_end(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "end")
    }

    pub fn one_fallback_ip(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "fallback_ip")
    }

    pub fn one_fallback_mask(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "fallback_mask")
    }

    pub fn one_gateway(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "gateway")
    }

    pub fn one_ip(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "ip")
    }

    pub fn one_lease(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "lease")
    }

    pub fn one_netmask(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "netmask")
    }

    pub fn one_new_net(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "new_net")
    }

    pub fn one_old_net(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "old_net")
    }

    pub fn one_role(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "role")
    }

    pub fn one_start(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "start")
    }

    pub fn one_text(obj: &Bound<'_, PyAny>) -> PyResult<String> {
        one(obj, "text")
    }

    pub fn optional_flavor(obj: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        optional(obj, "flavor")
    }

    pub fn optional_mode(obj: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        optional(obj, "mode")
    }
}

fn netmode_label_inner(mode: Option<String>) -> Result<Option<String>, String> {
    let out = port::netmode_label(mode)?;
    Ok(out)
}

/// `netmode_label`.
#[pyfunction]
#[pyo3(name = "netmode_label", signature = (mode))]
fn netmode_label_py(
    #[pyo3(from_py_with = crate::py_str::optional_mode)] mode: Option<String>,
) -> PyResult<Option<String>> {
    netmode_label_inner(mode).map_err(crate::error)
}

fn net_mode_inner(cfg: Bound<'_, PyAny>) -> Result<String, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::net_mode(cfg)?;
    Ok(out)
}

/// `net_mode`.
#[pyfunction]
#[pyo3(name = "net_mode", signature = (cfg))]
fn net_mode_py(cfg: Bound<'_, PyAny>) -> PyResult<String> {
    net_mode_inner(cfg).map_err(crate::error)
}

fn net_iface_inner(cfg: Bound<'_, PyAny>, n: i64) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::net_iface(cfg, n)?;
    Ok(out)
}

/// `net_iface`.
#[pyfunction]
#[pyo3(name = "net_iface", signature = (cfg, n))]
fn net_iface_py(py: Python<'_>, cfg: Bound<'_, PyAny>, n: i64) -> PyResult<Py<PyAny>> {
    net_iface_inner(cfg, n)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn net_ifaces_inner(cfg: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::net_ifaces(cfg)?;
    Ok(out)
}

/// `net_ifaces`.
#[pyfunction]
#[pyo3(name = "net_ifaces", signature = (cfg))]
fn net_ifaces_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    net_ifaces_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn main_role_inner(cfg: Bound<'_, PyAny>) -> Result<String, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::main_role(cfg)?;
    Ok(out)
}

/// `main_role`.
#[pyfunction]
#[pyo3(name = "main_role", signature = (cfg))]
fn main_role_py(cfg: Bound<'_, PyAny>) -> PyResult<String> {
    main_role_inner(cfg).map_err(crate::error)
}

fn main_iface_inner(
    cfg: Bound<'_, PyAny>,
    flavor: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::main_iface(cfg, flavor)?;
    Ok(out)
}

/// `main_iface`.
#[pyfunction]
#[pyo3(name = "main_iface", signature = (cfg, flavor=None))]
fn main_iface_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
) -> PyResult<Py<PyAny>> {
    main_iface_inner(cfg, flavor)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn _role_fix_inner(ifc: Bound<'_, PyAny>, role: String) -> Result<serde_json::Value, String> {
    let ifc: serde_json::Value = crate::pyconv::FromPy::from_py(&ifc)?;
    let out = port::_role_fix(ifc, role)?;
    Ok(out)
}

/// `_role_fix`.
#[pyfunction]
#[pyo3(name = "_role_fix", signature = (ifc, role))]
fn _role_fix_py(
    py: Python<'_>,
    ifc: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_role)] role: String,
) -> PyResult<Py<PyAny>> {
    _role_fix_inner(ifc, role)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn lan_ifaces_inner(cfg: Bound<'_, PyAny>) -> Result<Vec<serde_json::Value>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::lan_ifaces(cfg)?;
    Ok(out)
}

/// `lan_ifaces`.
#[pyfunction]
#[pyo3(name = "lan_ifaces", signature = (cfg))]
fn lan_ifaces_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    lan_ifaces_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn ip_mode_inner(cfg: Bound<'_, PyAny>, devname: String) -> Result<String, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::ip_mode(cfg, devname)?;
    Ok(out)
}

/// `ip_mode`.
#[pyfunction]
#[pyo3(name = "ip_mode", signature = (cfg, devname))]
fn ip_mode_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_devname)] devname: String,
) -> PyResult<String> {
    ip_mode_inner(cfg, devname).map_err(crate::error)
}

fn default_route_inner(cfg: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::default_route(cfg)?;
    Ok(out)
}

/// `default_route`.
#[pyfunction]
#[pyo3(name = "default_route", signature = (cfg))]
fn default_route_py(py: Python<'_>, cfg: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    default_route_inner(cfg)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn dns_servers_inner(cfg: Bound<'_, PyAny>) -> Result<Vec<String>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::dns_servers(cfg)?;
    Ok(out)
}

/// `dns_servers`.
#[pyfunction]
#[pyo3(name = "dns_servers", signature = (cfg))]
fn dns_servers_py(cfg: Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    dns_servers_inner(cfg).map_err(crate::error)
}

fn dhcp_fallback_inner(
    cfg: Bound<'_, PyAny>,
    devname: String,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::dhcp_fallback(cfg, devname)?;
    Ok(out)
}

/// `dhcp_fallback`.
#[pyfunction]
#[pyo3(name = "dhcp_fallback", signature = (cfg, devname))]
fn dhcp_fallback_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_devname)] devname: String,
) -> PyResult<Py<PyAny>> {
    dhcp_fallback_inner(cfg, devname)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn dhcp_server_inner(
    cfg: Bound<'_, PyAny>,
    devname: String,
) -> Result<Option<serde_json::Value>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::dhcp_server(cfg, devname)?;
    Ok(out)
}

/// `dhcp_server`.
#[pyfunction]
#[pyo3(name = "dhcp_server", signature = (cfg, devname))]
fn dhcp_server_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_devname)] devname: String,
) -> PyResult<Py<PyAny>> {
    dhcp_server_inner(cfg, devname)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn bridge_of_inner(cfg: Bound<'_, PyAny>, devname: String) -> Result<Option<i64>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::bridge_of(cfg, devname)?;
    Ok(out)
}

/// `bridge_of`.
#[pyfunction]
#[pyo3(name = "bridge_of", signature = (cfg, devname))]
fn bridge_of_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_devname)] devname: String,
) -> PyResult<Option<i64>> {
    bridge_of_inner(cfg, devname).map_err(crate::error)
}

fn prefix_len_inner(netmask: String) -> Result<Option<i64>, String> {
    let out = port::prefix_len(netmask)?;
    Ok(out)
}

/// `prefix_len`.
#[pyfunction]
#[pyo3(name = "prefix_len", signature = (netmask))]
fn prefix_len_py(
    #[pyo3(from_py_with = crate::py_str::one_netmask)] netmask: String,
) -> PyResult<Option<i64>> {
    prefix_len_inner(netmask).map_err(crate::error)
}

fn parse_mask_inner(text: String) -> Result<Option<String>, String> {
    let out = port::parse_mask(text)?;
    Ok(out)
}

/// `parse_mask`.
#[pyfunction]
#[pyo3(name = "parse_mask", signature = (text))]
fn parse_mask_py(
    #[pyo3(from_py_with = crate::py_str::one_text)] text: String,
) -> PyResult<Option<String>> {
    parse_mask_inner(text).map_err(crate::error)
}

fn ppp_index_inner(cfg: Bound<'_, PyAny>, devname: String) -> Result<Option<i64>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::ppp_index(cfg, devname)?;
    Ok(out)
}

/// `ppp_index`.
#[pyfunction]
#[pyo3(name = "ppp_index", signature = (cfg, devname))]
fn ppp_index_py(
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_devname)] devname: String,
) -> PyResult<Option<i64>> {
    ppp_index_inner(cfg, devname).map_err(crate::error)
}

fn pppoe_settings_inner(
    cfg: Bound<'_, PyAny>,
    devname: String,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::pppoe_settings(cfg, devname)?;
    Ok(out)
}

/// `pppoe_settings`.
#[pyfunction]
#[pyo3(name = "pppoe_settings", signature = (cfg, devname))]
fn pppoe_settings_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_devname)] devname: String,
) -> PyResult<Py<PyAny>> {
    pppoe_settings_inner(cfg, devname)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn pppoe_limits_inner(
    cfg: Bound<'_, PyAny>,
    ifc: Bound<'_, PyAny>,
    flavor: Option<String>,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let ifc: serde_json::Value = crate::pyconv::FromPy::from_py(&ifc)?;
    let out = port::pppoe_limits(cfg, ifc, flavor)?;
    Ok(out)
}

/// `pppoe_limits`.
#[pyfunction]
#[pyo3(name = "pppoe_limits", signature = (cfg, ifc, flavor))]
fn pppoe_limits_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    ifc: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
) -> PyResult<Py<PyAny>> {
    pppoe_limits_inner(cfg, ifc, flavor)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn describe_ip_inner(cfg: Bound<'_, PyAny>, ifc: Bound<'_, PyAny>) -> Result<String, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let ifc: serde_json::Value = crate::pyconv::FromPy::from_py(&ifc)?;
    let out = port::describe_ip(cfg, ifc)?;
    Ok(out)
}

/// `describe_ip`.
#[pyfunction]
#[pyo3(name = "describe_ip", signature = (cfg, ifc))]
fn describe_ip_py(cfg: Bound<'_, PyAny>, ifc: Bound<'_, PyAny>) -> PyResult<String> {
    describe_ip_inner(cfg, ifc).map_err(crate::error)
}

fn plan_dns_inner(
    cfg: Bound<'_, PyAny>,
    dns1: String,
    dns2: String,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::plan_dns(cfg, dns1, dns2)?;
    Ok(out)
}

/// `plan_dns`.
#[pyfunction]
#[pyo3(name = "plan_dns", signature = (cfg, dns1, dns2))]
fn plan_dns_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_dns1)] dns1: String,
    #[pyo3(from_py_with = crate::py_str::one_dns2)] dns2: String,
) -> PyResult<Py<PyAny>> {
    plan_dns_inner(cfg, dns1, dns2)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn plan_static_inner(
    cfg: Bound<'_, PyAny>,
    ifc: Bound<'_, PyAny>,
    ip: String,
    netmask: String,
    gateway: String,
    dns1: String,
    dns2: String,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let ifc: serde_json::Value = crate::pyconv::FromPy::from_py(&ifc)?;
    let out = port::plan_static(cfg, ifc, ip, netmask, gateway, dns1, dns2)?;
    Ok(out)
}

/// `plan_static`.
#[pyfunction]
#[pyo3(name = "plan_static", signature = (cfg, ifc, ip, netmask, gateway, dns1, dns2))]
fn plan_static_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    ifc: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_ip)] ip: String,
    #[pyo3(from_py_with = crate::py_str::one_netmask)] netmask: String,
    #[pyo3(from_py_with = crate::py_str::one_gateway)] gateway: String,
    #[pyo3(from_py_with = crate::py_str::one_dns1)] dns1: String,
    #[pyo3(from_py_with = crate::py_str::one_dns2)] dns2: String,
) -> PyResult<Py<PyAny>> {
    plan_static_inner(cfg, ifc, ip, netmask, gateway, dns1, dns2)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn plan_dhcp_inner(
    cfg: Bound<'_, PyAny>,
    ifc: Bound<'_, PyAny>,
    fallback_ip: String,
    fallback_mask: String,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let ifc: serde_json::Value = crate::pyconv::FromPy::from_py(&ifc)?;
    let out = port::plan_dhcp(cfg, ifc, fallback_ip, fallback_mask)?;
    Ok(out)
}

/// `plan_dhcp`.
#[pyfunction]
#[pyo3(name = "plan_dhcp", signature = (cfg, ifc, fallback_ip, fallback_mask))]
fn plan_dhcp_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    ifc: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_fallback_ip)] fallback_ip: String,
    #[pyo3(from_py_with = crate::py_str::one_fallback_mask)] fallback_mask: String,
) -> PyResult<Py<PyAny>> {
    plan_dhcp_inner(cfg, ifc, fallback_ip, fallback_mask)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn plan_pppoe_inner(
    cfg: Bound<'_, PyAny>,
    ifc: Bound<'_, PyAny>,
    s: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let ifc: serde_json::Value = crate::pyconv::FromPy::from_py(&ifc)?;
    let s: serde_json::Value = crate::pyconv::FromPy::from_py(&s)?;
    let out = port::plan_pppoe(cfg, ifc, s)?;
    Ok(out)
}

/// `plan_pppoe`.
#[pyfunction]
#[pyo3(name = "plan_pppoe", signature = (cfg, ifc, s))]
fn plan_pppoe_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    ifc: Bound<'_, PyAny>,
    s: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    plan_pppoe_inner(cfg, ifc, s)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn plan_lan_inner(
    cfg: Bound<'_, PyAny>,
    lan: Bound<'_, PyAny>,
    ip: String,
    netmask: String,
    dhcp_on: bool,
    start: String,
    end: String,
    lease: String,
) -> Result<serde_json::Value, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let lan: serde_json::Value = crate::pyconv::FromPy::from_py(&lan)?;
    let out = port::plan_lan(cfg, lan, ip, netmask, dhcp_on, start, end, lease)?;
    Ok(out)
}

/// `plan_lan`.
#[pyfunction]
#[pyo3(name = "plan_lan", signature = (cfg, lan, ip, netmask, dhcp_on, start=String::from(""), end=String::from(""), lease=String::from("600")))]
fn plan_lan_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    lan: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::one_ip)] ip: String,
    #[pyo3(from_py_with = crate::py_str::one_netmask)] netmask: String,
    dhcp_on: bool,
    #[pyo3(from_py_with = crate::py_str::one_start)] start: String,
    #[pyo3(from_py_with = crate::py_str::one_end)] end: String,
    #[pyo3(from_py_with = crate::py_str::one_lease)] lease: String,
) -> PyResult<Py<PyAny>> {
    plan_lan_inner(cfg, lan, ip, netmask, dhcp_on, start, end, lease)
        .map_err(crate::error)
        .and_then(|v| crate::pyconv::ToPy::into_py(v, py))
}

fn shift_into_inner(addr: String, old_net: String, new_net: String) -> Result<String, String> {
    let out = port::shift_into(addr, old_net, new_net)?;
    Ok(out)
}

/// `shift_into`.
#[pyfunction]
#[pyo3(name = "shift_into", signature = (addr, old_net, new_net))]
fn shift_into_py(
    #[pyo3(from_py_with = crate::py_str::one_addr)] addr: String,
    #[pyo3(from_py_with = crate::py_str::one_old_net)] old_net: String,
    #[pyo3(from_py_with = crate::py_str::one_new_net)] new_net: String,
) -> PyResult<String> {
    shift_into_inner(addr, old_net, new_net).map_err(crate::error)
}

fn net_problems_inner(
    cfg: Bound<'_, PyAny>,
    flavor: Option<String>,
) -> Result<Vec<serde_json::Value>, String> {
    let cfg: serde_json::Value = crate::pyconv::FromPy::from_py(&cfg)?;
    let out = port::net_problems(cfg, flavor)?;
    Ok(out)
}

/// `net_problems`.
#[pyfunction]
#[pyo3(name = "net_problems", signature = (cfg, flavor=None))]
fn net_problems_py(
    py: Python<'_>,
    cfg: Bound<'_, PyAny>,
    #[pyo3(from_py_with = crate::py_str::optional_flavor)] flavor: Option<String>,
) -> PyResult<Py<PyAny>> {
    net_problems_inner(cfg, flavor)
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
    m.add_function(wrap_pyfunction!(crate::netmode_label_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::net_mode_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::net_iface_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::net_ifaces_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::main_role_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::main_iface_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::_role_fix_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::lan_ifaces_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ip_mode_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::default_route_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::dns_servers_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::dhcp_fallback_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::dhcp_server_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::bridge_of_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::prefix_len_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::parse_mask_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::ppp_index_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::pppoe_settings_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::pppoe_limits_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::describe_ip_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_dns_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_static_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_dhcp_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_pppoe_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::plan_lan_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::shift_into_py, m)?)?;
    m.add_function(wrap_pyfunction!(crate::net_problems_py, m)?)?;
    Ok(())
}
