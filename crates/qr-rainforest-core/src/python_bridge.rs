//! `SOURCE/utils/python_bridge.jl` (module `PythonBridge`) — FFI boundary.
//!
//! The Julia file's whole function is Python interoperability via
//! PythonCall.jl (numpy/pandas conversion, PyTorch and Transformers
//! bridges, a web3.py bridge, Python class wrapping and Python→Julia
//! migration). There is no Python interpreter in this Rust workspace, so
//! — exactly as the design of record prescribes — this module is a
//! documented FFI shim surface: it models the bridge's API and reports
//! its capabilities honestly. Every operation that would need a live
//! Python runtime returns [`BridgeError::Unavailable`]; pure data-shape
//! conversions that need no interpreter (array ↔ nested-vector shape
//! checks) are implemented for real.

use std::collections::BTreeMap;

/// Errors reported by the FFI boundary. `Unavailable` is the honest
/// answer for anything requiring a live Python interpreter.
#[derive(Debug, Clone, PartialEq)]
pub enum BridgeError {
    Unavailable(String),
    InvalidShape(String),
}
impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BridgeError::Unavailable(m) => write!(f, "python bridge unavailable: {m}"),
            BridgeError::InvalidShape(m) => write!(f, "invalid shape: {m}"),
        }
    }
}
impl std::error::Error for BridgeError {}

fn unavailable(what: &str) -> BridgeError {
    BridgeError::Unavailable(format!("{what} requires a live Python interpreter (PythonCall equivalent), which is not linked into this crate"))
}

/// What this FFI surface can and cannot do — the capability report the
/// Julia `initialize_python_env` / `setup_conda_env` flow implied.
#[derive(Debug, Clone, PartialEq)]
pub struct BridgeCapabilities {
    pub python_linked: bool,
    pub numpy_conversion: bool,
    pub pandas_conversion: bool,
    pub pytorch_bridge: bool,
    pub transformers_bridge: bool,
    pub web3_bridge: bool,
}

/// Julia `initialize_python_env()` + `setup_conda_env(..)`: in Julia these
/// probed/created a conda env. Here initialisation only reports the
/// (absent) linkage; it never pretends an environment exists.
#[derive(Debug, Clone, PartialEq)]
pub struct PythonBridge {
    pub env_name: String,
    pub capabilities: BridgeCapabilities,
}

impl PythonBridge {
    pub fn initialize(env_name: &str) -> Self {
        PythonBridge {
            env_name: env_name.to_string(),
            capabilities: BridgeCapabilities {
                python_linked: false,
                numpy_conversion: false,
                pandas_conversion: false,
                pytorch_bridge: false,
                transformers_bridge: false,
                web3_bridge: false,
            },
        }
    }

    /// Julia `pyimport_try(module)`.
    pub fn pyimport_try(&self, _module_name: &str) -> Result<(), BridgeError> {
        Err(unavailable("pyimport"))
    }
    /// Julia `run_python_code(code)`.
    pub fn run_python_code(&self, _code: &str) -> Result<serde_json::Value, BridgeError> {
        Err(unavailable("run_python_code"))
    }
    /// Julia `python_eval(expression, globals)`.
    pub fn python_eval(
        &self,
        _expression: &str,
        _globals: &BTreeMap<String, serde_json::Value>,
    ) -> Result<serde_json::Value, BridgeError> {
        Err(unavailable("python_eval"))
    }
    /// Julia `import_python_module(module_path)` / `wrap_python_class(..)`.
    pub fn import_python_module(&self, _module_path: &str) -> Result<(), BridgeError> {
        Err(unavailable("import_python_module"))
    }
    /// Julia `migrate_python_to_julia(..)` — in Rust terms a Python→Rust
    /// migration helper; also interpreter-dependent for parsing, so it
    /// reports unavailable rather than emitting pseudo-converted code.
    pub fn migrate_python_source(&self, _source: &str) -> Result<String, BridgeError> {
        Err(unavailable("migrate_python_to_julia"))
    }
}

/// Julia `numpy_to_julia` / `julia_to_numpy` shape logic, interpreter-free:
/// validates a rectangular nested array and returns its shape. The actual
/// numpy object conversion remains behind the FFI boundary above.
pub fn nested_array_shape(values: &[Vec<f64>]) -> Result<Vec<usize>, BridgeError> {
    if values.is_empty() {
        return Ok(vec![0, 0]);
    }
    let width = values[0].len();
    if values.iter().any(|row| row.len() != width) {
        return Err(BridgeError::InvalidShape(
            "ragged nested array has no numpy shape".into(),
        ));
    }
    Ok(vec![values.len(), width])
}

/// Sub-bridge surfaces from the Julia file's nested modules. Each is a
/// trait so a future linked interpreter can implement it; the provided
/// `Unavailable*` impls are the current, honest state.
pub trait PyTorchBridge {
    fn create_tensor(&self, data: &[f64]) -> Result<Vec<f64>, BridgeError>;
    fn load_model(&self, path: &str) -> Result<(), BridgeError>;
    fn save_model(&self, path: &str) -> Result<(), BridgeError>;
}
pub trait TransformersBridge {
    fn load_model(&self, name: &str) -> Result<(), BridgeError>;
    fn load_tokenizer(&self, name: &str) -> Result<(), BridgeError>;
    fn tokenize(&self, text: &str) -> Result<Vec<u32>, BridgeError>;
    fn generate_text(&self, prompt: &str, max_length: usize) -> Result<String, BridgeError>;
}
pub trait Web3PyBridge {
    fn connect_to_network(&self, rpc_url: &str) -> Result<(), BridgeError>;
    fn get_balance(&self, address: &str) -> Result<f64, BridgeError>;
}

/// The unavailable implementation of all three sub-bridges.
#[derive(Debug, Clone, Copy, Default)]
pub struct UnavailablePythonBridges;
impl PyTorchBridge for UnavailablePythonBridges {
    fn create_tensor(&self, _data: &[f64]) -> Result<Vec<f64>, BridgeError> {
        Err(unavailable("pytorch create_tensor"))
    }
    fn load_model(&self, _path: &str) -> Result<(), BridgeError> {
        Err(unavailable("pytorch load_model"))
    }
    fn save_model(&self, _path: &str) -> Result<(), BridgeError> {
        Err(unavailable("pytorch save_model"))
    }
}
impl TransformersBridge for UnavailablePythonBridges {
    fn load_model(&self, _name: &str) -> Result<(), BridgeError> {
        Err(unavailable("transformers load_model"))
    }
    fn load_tokenizer(&self, _name: &str) -> Result<(), BridgeError> {
        Err(unavailable("transformers load_tokenizer"))
    }
    fn tokenize(&self, _text: &str) -> Result<Vec<u32>, BridgeError> {
        Err(unavailable("transformers tokenize"))
    }
    fn generate_text(&self, _prompt: &str, _max_length: usize) -> Result<String, BridgeError> {
        Err(unavailable("transformers generate_text"))
    }
}
impl Web3PyBridge for UnavailablePythonBridges {
    fn connect_to_network(&self, _rpc_url: &str) -> Result<(), BridgeError> {
        Err(unavailable("web3.py connect"))
    }
    fn get_balance(&self, _address: &str) -> Result<f64, BridgeError> {
        Err(unavailable("web3.py get_balance"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capabilities_report_no_python() {
        let b = PythonBridge::initialize("supercomputer_programming");
        assert!(!b.capabilities.python_linked);
        assert!(!b.capabilities.pytorch_bridge);
        assert_eq!(b.env_name, "supercomputer_programming");
    }

    #[test]
    fn interpreter_ops_are_unavailable_not_faked() {
        let b = PythonBridge::initialize("x");
        assert!(matches!(
            b.run_python_code("1+1"),
            Err(BridgeError::Unavailable(_))
        ));
        assert!(matches!(
            UnavailablePythonBridges.tokenize("hi"),
            Err(BridgeError::Unavailable(_))
        ));
    }

    #[test]
    fn shape_check_is_real() {
        assert_eq!(
            nested_array_shape(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap(),
            vec![2, 2]
        );
        assert!(matches!(
            nested_array_shape(&[vec![1.0], vec![1.0, 2.0]]),
            Err(BridgeError::InvalidShape(_))
        ));
    }
}
