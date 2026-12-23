//! Port of `010_template-patterns/prompt_program_template.jl`.
//!
//! The source's `PromptProgram` is an immutable struct whose `functions`
//! map holds Julia closures and whose `variables` map holds `Any` values;
//! here functions are `Rc<dyn Fn(&HashMap<String, Value>) -> String>` and
//! variables are `serde_json::Value`s. `compile_prompt_program` in the
//! source computes the spec's SHA-256 "blockchain hash" but — because the
//! struct is immutable and constructed before the hash — never stores it
//! (the constructed program keeps `blockchain_hash = nothing`). That quirk
//! is preserved: the hash is available from [`program_spec_hash`], and
//! compiled programs carry `None`, exactly as the source leaves them.

use std::collections::HashMap;
use std::rc::Rc;

use serde_json::{Map, Value};

use crate::rng::now_epoch_secs;
use crate::sha256::sha256_hex;

/// A compiled prompt-program function (Julia: values of
/// `Dict{Symbol, Function}`).
pub type PromptFunction = Rc<dyn Fn(&HashMap<String, Value>) -> String>;

/// A compiled prompt program with quantum optimisation state
/// (Julia `PromptProgram`).
pub struct PromptProgram {
    pub name: String,
    pub version: String,
    pub instructions: Vec<String>,
    pub functions: HashMap<String, PromptFunction>,
    pub variables: HashMap<String, Value>,
    pub quantum_state: HashMap<String, f64>,
    pub blockchain_hash: Option<String>,
    /// Epoch seconds (Julia: `DateTime`).
    pub compilation_time: i64,
}

impl PromptProgram {
    /// Julia inner constructor: `PromptProgram(name; version="1.0.0")`.
    pub fn new(name: &str, version: &str) -> Self {
        let quantum_state = HashMap::from([
            ("coherence".to_string(), 1.0),
            ("entanglement".to_string(), 0.0),
            ("superposition".to_string(), 1.0),
        ]);
        PromptProgram {
            name: name.to_string(),
            version: version.to_string(),
            instructions: Vec::new(),
            functions: HashMap::new(),
            variables: HashMap::new(),
            quantum_state,
            blockchain_hash: None,
            compilation_time: now_epoch_secs(),
        }
    }
}

/// The hash the source's compiler computes for a spec:
/// SHA-256 of its JSON writing (Julia: `bytes2hex(sha256(JSON3.write(spec)))`).
pub fn program_spec_hash(program_spec: &Map<String, Value>) -> String {
    sha256_hex(&Value::Object(program_spec.clone()).to_string())
}

/// Compile a prompt program specification (Julia `compile_prompt_program`).
/// Name defaults to "unnamed", version to "1.0.0", as in the source.
pub fn compile_prompt_program(program_spec: &Map<String, Value>) -> PromptProgram {
    let name = program_spec
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("unnamed");
    let version = program_spec
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("1.0.0");
    // The source computes this hash and logs it; see the module docs for why
    // it is not stored on the returned program.
    let _hash = program_spec_hash(program_spec);
    PromptProgram::new(name, version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn compile_defaults() {
        let spec = Map::new();
        let program = compile_prompt_program(&spec);
        assert_eq!(program.name, "unnamed");
        assert_eq!(program.version, "1.0.0");
        assert_eq!(program.quantum_state["coherence"], 1.0);
        assert!(program.blockchain_hash.is_none());
    }

    #[test]
    fn compile_named_spec_and_hash() {
        let mut spec = Map::new();
        spec.insert("name".to_string(), json!("analyzer"));
        spec.insert("version".to_string(), json!("2.0.0"));
        let program = compile_prompt_program(&spec);
        assert_eq!(program.name, "analyzer");
        assert_eq!(program_spec_hash(&spec).len(), 64);
    }
}
