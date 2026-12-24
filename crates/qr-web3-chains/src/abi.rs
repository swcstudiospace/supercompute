//! ABI value model, encoding and decoding — ported from the
//! "Encoding/Decoding Functions" sections of `ethereum_client.jl` and
//! `polygon_client.jl`.
//!
//! The Julia code passes `Vector{Any}` parameters; here they are the typed
//! [`AbiValue`] enum. The encoding itself is the sources' *simplified*
//! encoding (the Polygon source says so explicitly: "would use proper ABI
//! encoder in production") — 32-byte left-padded words, addresses as their
//! hex body, strings as their UTF-8 bytes hex-padded. It is reproduced
//! faithfully, not upgraded to full ABI head/tail encoding.
//!
//! Two modelling notes:
//! - Julia `BigInt` values are modelled as `u128` (see [`Wei`]).
//! - The method ID uses the first 4 bytes of SHA-256 of the signature,
//!   exactly as the Julia sources do (their comment: "Using SHA256 as
//!   approximation (would use Keccak256 in production)").

use std::fmt;

use crate::sha256::{bytes_to_hex, sha256};

/// An Ethereum value amount (wei). The Julia sources use `BigInt`; `u128`
/// covers up to ~3.4×10^38 wei ≈ 3.4×10^20 ETH — several orders of magnitude
/// beyond total ETH supply (~1.2×10^26 wei) — so no realistic amount is
/// unrepresentable. Hex strings too large for `u128` are rejected by
/// [`Wei::from_hex`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Wei(pub u128);

impl Wei {
    pub fn to_hex(self) -> String {
        format!("0x{:x}", self.0)
    }
    pub fn from_hex(s: &str) -> Result<Wei, AbiError> {
        let body = s.strip_prefix("0x").unwrap_or(s);
        u128::from_str_radix(body, 16)
            .map(Wei)
            .map_err(|_| AbiError::HexOverflow(s.to_string()))
    }
}

impl fmt::Display for Wei {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AbiError {
    HexOverflow(String),
    InvalidHex(String),
    UnknownMethod(String),
    MalformedData(String),
}

impl fmt::Display for AbiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AbiError::HexOverflow(s) => write!(f, "hex value exceeds u128: {s}"),
            AbiError::InvalidHex(s) => write!(f, "invalid hex: {s}"),
            AbiError::UnknownMethod(m) => write!(f, "method not in ABI: {m}"),
            AbiError::MalformedData(m) => write!(f, "malformed data: {m}"),
        }
    }
}
impl std::error::Error for AbiError {}

/// A typed ABI parameter (Julia: elements of `Vector{Any}`).
#[derive(Debug, Clone, PartialEq)]
pub enum AbiValue {
    /// Unsigned integer, encoded as a 256-bit word.
    Uint(u128),
    /// Signed integer, encoded two's-complement as in the Ethereum source.
    Int(i128),
    /// `"0x"`-prefixed 20-byte address.
    Address(String),
    /// An array of addresses (the Ethereum source's tuple/array branch).
    AddressArray(Vec<String>),
    /// A tuple of values, encoded by concatenating each element's word(s)
    /// (the source's treatment of the Uniswap V3 swap tuple).
    Tuple(Vec<AbiValue>),
    /// Any other value: encoded from its string form's bytes, as in the
    /// sources' fallback branch.
    Str(String),
}

fn pad_word(hex: &str) -> String {
    format!("{hex:0>64}")
}

fn encode_uint_word(v: u128) -> String {
    pad_word(&format!("{v:x}"))
}

fn encode_int_word(v: i128) -> String {
    // Two's complement over 256 bits, as in the Ethereum source:
    // negative values become 2^256 + v. The low 128 bits are exact; the
    // high bits are all-ones for negatives, all-zero otherwise.
    if v >= 0 {
        encode_uint_word(v as u128)
    } else {
        let low = (v as u128).to_string();
        let _ = low;
        // 2^256 + v rendered in hex: 32 bytes of 0xff-prefixed two's complement.
        let bytes = v.to_be_bytes();
        let mut word = [0xffu8; 32];
        word[16..].copy_from_slice(&bytes);
        bytes_to_hex(&word)
    }
}

/// Encode a parameter list (Julia `encode_parameters`).
pub fn encode_parameters(params: &[AbiValue]) -> String {
    let mut encoded = String::new();
    for param in params {
        match param {
            AbiValue::AddressArray(addrs) => {
                for addr in addrs {
                    encoded.push_str(&pad_word(addr.strip_prefix("0x").unwrap_or(addr)));
                }
            }
            AbiValue::Uint(v) => encoded.push_str(&encode_uint_word(*v)),
            AbiValue::Int(v) => encoded.push_str(&encode_int_word(*v)),
            AbiValue::Address(addr) => {
                encoded.push_str(&pad_word(addr.strip_prefix("0x").unwrap_or(addr)));
            }
            AbiValue::Tuple(items) => {
                encoded.push_str(&encode_parameters(items));
            }
            AbiValue::Str(s) => {
                let hex = bytes_to_hex(s.as_bytes());
                encoded.push_str(&pad_word(&hex));
            }
        }
    }
    encoded
}

/// One ABI method entry (Julia: `abi[method]` dict with
/// signature/inputs/outputs).
#[derive(Debug, Clone, PartialEq)]
pub struct AbiMethod {
    pub signature: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}

impl AbiMethod {
    pub fn new(signature: &str, inputs: &[&str], outputs: &[&str]) -> Self {
        AbiMethod {
            signature: signature.to_string(),
            inputs: inputs.iter().map(|s| s.to_string()).collect(),
            outputs: outputs.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// Encode a function call (Julia `encode_function_call`): `0x` + first 4
/// bytes of SHA-256(signature) + encoded parameters.
pub fn encode_function_call(
    method: &str,
    params: &[AbiValue],
    abi: &std::collections::HashMap<String, AbiMethod>,
) -> Result<String, AbiError> {
    let entry = abi
        .get(method)
        .ok_or_else(|| AbiError::UnknownMethod(method.to_string()))?;
    let hash = sha256(entry.signature.as_bytes());
    let method_id = bytes_to_hex(&hash[..4]);
    Ok(format!("0x{method_id}{}", encode_parameters(params)))
}

/// A decoded result value (Julia `decode_result` returns `Any`).
#[derive(Debug, Clone, PartialEq)]
pub enum DecodedValue {
    Uint(u128),
    Int(i128),
    Address(String),
    Bool(bool),
    /// Raw hex body for types the sources do not decode.
    Raw(String),
    Multiple(Vec<DecodedValue>),
}

fn parse_word(chunk: &str) -> Result<u128, AbiError> {
    // Words are 64 hex chars; the low 32 hex chars are the u128 value.
    if chunk.len() > 32 {
        let (high, low) = chunk.split_at(chunk.len() - 32);
        if high.chars().any(|c| c != '0') {
            return Err(AbiError::HexOverflow(chunk.to_string()));
        }
        u128::from_str_radix(low, 16).map_err(|_| AbiError::InvalidHex(chunk.to_string()))
    } else {
        u128::from_str_radix(chunk, 16).map_err(|_| AbiError::InvalidHex(chunk.to_string()))
    }
}

fn decode_word(data: &str, ty: &str) -> Result<DecodedValue, AbiError> {
    match ty {
        "uint256" | "uint80" => Ok(DecodedValue::Uint(parse_word(data)?)),
        "int256" => {
            // Two's complement, as in the Ethereum source: values above
            // 2^255 wrap negative. Within u128 modelling, a word whose top
            // bit pattern indicates a negative 256-bit value decodes via its
            // low 128 bits sign-extended.
            if data.len() == 64 && data.starts_with("ffffffffffffffff") {
                let low = &data[32..];
                let v = u128::from_str_radix(low, 16)
                    .map_err(|_| AbiError::InvalidHex(data.to_string()))?;
                Ok(DecodedValue::Int(v as i128))
            } else {
                Ok(DecodedValue::Int(parse_word(data)? as i128))
            }
        }
        "address" => {
            if data.len() < 40 {
                return Err(AbiError::MalformedData(data.to_string()));
            }
            Ok(DecodedValue::Address(format!(
                "0x{}",
                &data[data.len() - 40..]
            )))
        }
        "bool" => Ok(DecodedValue::Bool(data.ends_with('1'))),
        _ => Ok(DecodedValue::Raw(data.to_string())),
    }
}

/// Decode return data (Julia `decode_result`). Single-output results decode
/// to a bare [`DecodedValue`]; multiple outputs decode per 64-char word into
/// [`DecodedValue::Multiple`], as in the Ethereum source.
pub fn decode_result(hex_data: &str, output_types: &[String]) -> Result<DecodedValue, AbiError> {
    let data = hex_data.strip_prefix("0x").unwrap_or(hex_data);
    if output_types.len() == 1 {
        return decode_word(data, &output_types[0]);
    }
    let mut results = Vec::new();
    let mut offset = 0usize;
    for ty in output_types {
        if matches!(
            ty.as_str(),
            "uint256" | "int256" | "uint80" | "address" | "bool"
        ) {
            if offset + 64 > data.len() {
                return Err(AbiError::MalformedData(hex_data.to_string()));
            }
            results.push(decode_word(&data[offset..offset + 64], ty)?);
            offset += 64;
        }
    }
    Ok(DecodedValue::Multiple(results))
}

/// Parse a `0x`-prefixed hex integer (Julia: `parse(Int, hex[3:end], base=16)`).
pub fn parse_hex_i64(s: &str) -> Result<i64, AbiError> {
    let body = s.strip_prefix("0x").unwrap_or(s);
    i64::from_str_radix(body, 16).map_err(|_| AbiError::InvalidHex(s.to_string()))
}

/// Parse a `0x`-prefixed hex integer into `u64`.
pub fn parse_hex_u64(s: &str) -> Result<u64, AbiError> {
    let body = s.strip_prefix("0x").unwrap_or(s);
    u64::from_str_radix(body, 16).map_err(|_| AbiError::InvalidHex(s.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn uint_encoding_is_32_byte_word() {
        assert_eq!(
            encode_parameters(&[AbiValue::Uint(255)]),
            "00000000000000000000000000000000000000000000000000000000000000ff"
        );
    }

    #[test]
    fn negative_int_uses_twos_complement() {
        let enc = encode_parameters(&[AbiValue::Int(-1)]);
        assert_eq!(enc, "f".repeat(64));
    }

    #[test]
    fn address_encoding() {
        let enc = encode_parameters(&[AbiValue::Address(
            "0x1111111111111111111111111111111111111111".into(),
        )]);
        assert_eq!(
            enc,
            "0000000000000000000000001111111111111111111111111111111111111111"
        );
    }

    #[test]
    fn function_call_selector_matches_sha256_prefix() {
        let abi = HashMap::from([(
            "latestAnswer".to_string(),
            AbiMethod::new("latestAnswer()", &[], &["int256"]),
        )]);
        let call = encode_function_call("latestAnswer", &[], &abi).unwrap();
        let expected = format!(
            "0x{}",
            crate::sha256::bytes_to_hex(&sha256(b"latestAnswer()")[..4])
        );
        assert_eq!(call, expected);
    }

    #[test]
    fn decode_single_uint_and_address() {
        let word = format!("{:0>64}", "ff");
        assert_eq!(
            decode_result(&format!("0x{word}"), &["uint256".to_string()]).unwrap(),
            DecodedValue::Uint(255)
        );
        let addr_word = format!("{:0>64}", "1111111111111111111111111111111111111111");
        assert_eq!(
            decode_result(&addr_word, &["address".to_string()]).unwrap(),
            DecodedValue::Address("0x1111111111111111111111111111111111111111".into())
        );
    }

    #[test]
    fn decode_tuple_outputs() {
        // Chainlink latestRoundData shape: (uint80, int256, uint256, uint256, uint80)
        let w = |v: u128| format!("{v:064x}");
        let data = format!("0x{}{}{}{}{}", w(1), w(2000), w(3), w(4), w(1));
        let types: Vec<String> = ["uint80", "int256", "uint256", "uint256", "uint80"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        match decode_result(&data, &types).unwrap() {
            DecodedValue::Multiple(vals) => {
                assert_eq!(vals[1], DecodedValue::Int(2000));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn wei_hex_roundtrip() {
        assert_eq!(Wei(255).to_hex(), "0xff");
        assert_eq!(Wei::from_hex("0xff").unwrap(), Wei(255));
    }
}
