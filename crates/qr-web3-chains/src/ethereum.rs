//! Port of `010_function-patterns/lib/ethereum_client.jl` (module `EthereumClient`).
//!
//! All JSON-RPC goes through an injected [`RpcTransport`]; request
//! construction, gas maths, receipt parsing and ABI coding are the source's
//! logic. Julia's `wait_for_receipt` exponential backoff is preserved via an
//! injectable sleeper (tests substitute a no-op); the source's random jitter
//! is replaced by its midpoint (0.25s), noted here because this crate carries
//! no RNG.

use std::collections::HashMap;
use std::time::Duration;

use serde_json::{Map, Value};

use crate::abi::{
    decode_result, encode_function_call, encode_parameters, parse_hex_i64, parse_hex_u64,
    AbiMethod, AbiValue, DecodedValue, Wei,
};
use crate::rpc::{result_field, rpc_call, RpcError, RpcTransport};

/// Julia `EthereumNetwork`.
#[derive(Debug, Clone, PartialEq)]
pub struct EthereumNetwork {
    pub name: String,
    pub chain_id: u64,
    pub rpc_url: String,
    pub explorer_url: String,
    pub native_token: String,
    pub decimals: u32,
    pub gas_multiplier: f64,
}

/// Julia `ETHEREUM_MAINNET`.
pub fn ethereum_mainnet() -> EthereumNetwork {
    EthereumNetwork {
        name: "Ethereum Mainnet".into(),
        chain_id: 1,
        rpc_url: "https://mainnet.infura.io/v3/YOUR-PROJECT-ID".into(),
        explorer_url: "https://etherscan.io".into(),
        native_token: "ETH".into(),
        decimals: 18,
        gas_multiplier: 1.2,
    }
}

/// Julia `ETHEREUM_SEPOLIA`.
pub fn ethereum_sepolia() -> EthereumNetwork {
    EthereumNetwork {
        name: "Ethereum Sepolia".into(),
        chain_id: 11155111,
        rpc_url: "https://sepolia.infura.io/v3/YOUR-PROJECT-ID".into(),
        explorer_url: "https://sepolia.etherscan.io".into(),
        native_token: "ETH".into(),
        decimals: 18,
        gas_multiplier: 1.1,
    }
}

/// Julia `ETHEREUM_GOERLI`.
pub fn ethereum_goerli() -> EthereumNetwork {
    EthereumNetwork {
        name: "Ethereum Goerli".into(),
        chain_id: 5,
        rpc_url: "https://goerli.infura.io/v3/YOUR-PROJECT-ID".into(),
        explorer_url: "https://goerli.etherscan.io".into(),
        native_token: "ETH".into(),
        decimals: 18,
        gas_multiplier: 1.1,
    }
}

/// Julia `Transaction` (EIP-1559 fields).
#[derive(Debug, Clone, PartialEq)]
pub struct EthTransaction {
    pub from: String,
    pub to: Option<String>,
    pub value: Wei,
    pub data: String,
    pub gas: Option<u64>,
    pub max_fee_per_gas: Option<Wei>,
    pub max_priority_fee_per_gas: Option<Wei>,
    pub nonce: Option<u64>,
    pub chain_id: u64,
    /// EIP-2930 access list, kept as raw JSON (Julia: `Vector{Dict}`).
    pub access_list: Option<Value>,
}

/// Julia `ContractCall`.
#[derive(Debug, Clone, PartialEq)]
pub struct EthContractCall {
    pub contract_address: String,
    pub method: String,
    pub params: Vec<AbiValue>,
    pub abi: HashMap<String, AbiMethod>,
    pub from: Option<String>,
}

/// Julia `TransactionReceipt`.
#[derive(Debug, Clone, PartialEq)]
pub struct EthTransactionReceipt {
    pub transaction_hash: String,
    pub block_number: u64,
    pub gas_used: u64,
    pub effective_gas_price: Wei,
    pub status: bool,
    pub contract_address: Option<String>,
    pub logs: Vec<Value>,
    /// Transaction type (0=legacy, 1=EIP-2930, 2=EIP-1559).
    pub tx_type: u64,
}

/// Julia `get_eip1559_gas_prices` return dict, typed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GasPrices {
    pub base_fee_per_gas: Wei,
    pub max_priority_fee_per_gas: Wei,
    pub max_fee_per_gas: Wei,
}

/// Backoff delay for receipt polling attempt `i` (1-based), per the source:
/// `min(1.0 * 1.5^(i-1), 10.0)` plus jitter — with the source's
/// `rand() * 0.5` jitter replaced by its midpoint 0.25.
pub fn backoff_delay(attempt: u32) -> Duration {
    let base = (1.5f64.powi(attempt as i32 - 1)).min(10.0);
    Duration::from_secs_f64(base + 0.25)
}

/// Ethereum client bound to a network and a transport.
pub struct EthereumClient<T: RpcTransport> {
    pub network: EthereumNetwork,
    pub transport: T,
    sleeper: Box<dyn Fn(Duration)>,
    next_id: std::cell::Cell<u64>,
}

impl<T: RpcTransport> EthereumClient<T> {
    pub fn new(network: EthereumNetwork, transport: T) -> Self {
        EthereumClient {
            network,
            transport,
            sleeper: Box::new(std::thread::sleep),
            next_id: std::cell::Cell::new(1),
        }
    }

    /// Substitute the sleep implementation (tests use a no-op).
    pub fn with_sleeper(mut self, sleeper: impl Fn(Duration) + 'static) -> Self {
        self.sleeper = Box::new(sleeper);
        self
    }

    fn call(&self, method: &str, params: Value) -> Result<Value, RpcError> {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        rpc_call(&self.transport, &self.network.rpc_url, method, params, id)
    }

    /// Julia `get_balance` — balance in wei.
    pub fn get_balance(&self, address: &str) -> Result<Wei, RpcError> {
        let response = self.call("eth_getBalance", serde_json::json!([address, "latest"]))?;
        let hex = result_field(&response)?
            .as_str()
            .ok_or_else(|| RpcError::MalformedResponse("balance not a string".into()))?;
        Wei::from_hex(hex).map_err(|e| RpcError::MalformedResponse(e.to_string()))
    }

    /// Julia `get_nonce`.
    pub fn get_nonce(&self, address: &str) -> Result<u64, RpcError> {
        let response = self.call(
            "eth_getTransactionCount",
            serde_json::json!([address, "pending"]),
        )?;
        let hex = result_field(&response)?
            .as_str()
            .ok_or_else(|| RpcError::MalformedResponse("nonce not a string".into()))?;
        parse_hex_u64(hex).map_err(|e| RpcError::MalformedResponse(e.to_string()))
    }

    /// Julia `get_eip1559_gas_prices`: max fee = base fee × 2 + priority fee.
    pub fn get_eip1559_gas_prices(&self) -> Result<GasPrices, RpcError> {
        let block = self.call("eth_getBlockByNumber", serde_json::json!(["latest", false]))?;
        let base_hex = result_field(&block)?
            .get("baseFeePerGas")
            .and_then(|v| v.as_str())
            .ok_or_else(|| RpcError::MalformedResponse("missing baseFeePerGas".into()))?;
        let base_fee =
            Wei::from_hex(base_hex).map_err(|e| RpcError::MalformedResponse(e.to_string()))?;

        let priority = self.call("eth_maxPriorityFeePerGas", serde_json::json!([]))?;
        let priority_hex = result_field(&priority)?
            .as_str()
            .ok_or_else(|| RpcError::MalformedResponse("priority fee not a string".into()))?;
        let priority_fee =
            Wei::from_hex(priority_hex).map_err(|e| RpcError::MalformedResponse(e.to_string()))?;

        Ok(GasPrices {
            base_fee_per_gas: base_fee,
            max_priority_fee_per_gas: priority_fee,
            max_fee_per_gas: Wei(base_fee.0 * 2 + priority_fee.0),
        })
    }

    /// Julia `estimate_gas`.
    pub fn estimate_gas(&self, tx: &EthTransaction) -> Result<u64, RpcError> {
        let mut obj = Map::new();
        obj.insert("from".into(), Value::String(tx.from.clone()));
        obj.insert(
            "to".into(),
            tx.to.clone().map(Value::String).unwrap_or(Value::Null),
        );
        obj.insert(
            "value".into(),
            Value::String(if tx.value.0 > 0 {
                tx.value.to_hex()
            } else {
                "0x0".into()
            }),
        );
        obj.insert("data".into(), Value::String(tx.data.clone()));
        if let Some(fee) = tx.max_fee_per_gas {
            obj.insert("maxFeePerGas".into(), Value::String(fee.to_hex()));
        }
        if let Some(fee) = tx.max_priority_fee_per_gas {
            obj.insert("maxPriorityFeePerGas".into(), Value::String(fee.to_hex()));
        }
        let response = self.call("eth_estimateGas", Value::Array(vec![Value::Object(obj)]))?;
        let hex = result_field(&response)?
            .as_str()
            .ok_or_else(|| RpcError::MalformedResponse("gas estimate not a string".into()))?;
        parse_hex_u64(hex).map_err(|e| RpcError::MalformedResponse(e.to_string()))
    }

    /// Julia `send_transaction` (EIP-1559, type 0x2).
    pub fn send_transaction(&self, tx: &EthTransaction) -> Result<EthTransactionReceipt, RpcError> {
        let mut obj = Map::new();
        obj.insert("from".into(), Value::String(tx.from.clone()));
        obj.insert(
            "to".into(),
            tx.to.clone().map(Value::String).unwrap_or(Value::Null),
        );
        obj.insert("value".into(), Value::String(tx.value.to_hex()));
        obj.insert("data".into(), Value::String(tx.data.clone()));
        if let Some(gas) = tx.gas {
            obj.insert("gas".into(), Value::String(format!("0x{gas:x}")));
        }
        if let Some(fee) = tx.max_fee_per_gas {
            obj.insert("maxFeePerGas".into(), Value::String(fee.to_hex()));
        }
        if let Some(fee) = tx.max_priority_fee_per_gas {
            obj.insert("maxPriorityFeePerGas".into(), Value::String(fee.to_hex()));
        }
        if let Some(nonce) = tx.nonce {
            obj.insert("nonce".into(), Value::String(format!("0x{nonce:x}")));
        }
        obj.insert(
            "chainId".into(),
            Value::String(format!("0x{:x}", tx.chain_id)),
        );
        obj.insert("type".into(), Value::String("0x2".into()));
        if let Some(access_list) = &tx.access_list {
            obj.insert("accessList".into(), access_list.clone());
        }
        let response = self.call(
            "eth_sendTransaction",
            Value::Array(vec![Value::Object(obj)]),
        )?;
        let tx_hash = result_field(&response)?
            .as_str()
            .ok_or_else(|| RpcError::MalformedResponse("tx hash not a string".into()))?
            .to_string();
        self.wait_for_receipt(&tx_hash)
    }

    /// Julia `wait_for_receipt` — up to 120 attempts with backoff.
    pub fn wait_for_receipt(&self, tx_hash: &str) -> Result<EthTransactionReceipt, RpcError> {
        for attempt in 1..=120u32 {
            let response = self.call("eth_getTransactionReceipt", serde_json::json!([tx_hash]))?;
            if let Some(receipt) = response.get("result").filter(|r| !r.is_null()) {
                return parse_receipt(tx_hash, receipt);
            }
            (self.sleeper)(backoff_delay(attempt));
        }
        Err(RpcError::Timeout(tx_hash.to_string()))
    }

    /// Julia `call_contract` — read-only `eth_call`, decoded per the ABI.
    pub fn call_contract(&self, call: &EthContractCall) -> Result<DecodedValue, RpcError> {
        let data = encode_function_call(&call.method, &call.params, &call.abi)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?;
        let mut obj = Map::new();
        obj.insert("to".into(), Value::String(call.contract_address.clone()));
        obj.insert("data".into(), Value::String(data));
        obj.insert(
            "from".into(),
            call.from.clone().map(Value::String).unwrap_or(Value::Null),
        );
        let response = self.call(
            "eth_call",
            Value::Array(vec![Value::Object(obj), Value::String("latest".into())]),
        )?;
        let result = result_field(&response)?
            .as_str()
            .ok_or_else(|| RpcError::MalformedResponse("call result not a string".into()))?;
        let outputs = call
            .abi
            .get(&call.method)
            .map(|m| m.outputs.clone())
            .unwrap_or_default();
        decode_result(result, &outputs).map_err(|e| RpcError::MalformedResponse(e.to_string()))
    }

    /// Julia `deploy_contract`.
    pub fn deploy_contract(
        &self,
        bytecode: &str,
        constructor_params: &[AbiValue],
        from: &str,
    ) -> Result<EthTransactionReceipt, RpcError> {
        let encoded_params = encode_parameters(constructor_params);
        let gas_prices = self.get_eip1559_gas_prices()?;
        let mut tx = EthTransaction {
            from: from.to_string(),
            to: None,
            value: Wei(0),
            data: format!("{bytecode}{encoded_params}"),
            gas: None,
            max_fee_per_gas: Some(gas_prices.max_fee_per_gas),
            max_priority_fee_per_gas: Some(gas_prices.max_priority_fee_per_gas),
            nonce: None,
            chain_id: self.network.chain_id,
            access_list: None,
        };
        let gas_estimate = self.estimate_gas(&tx)?;
        tx.gas = Some((gas_estimate as f64 * self.network.gas_multiplier) as u64);
        tx.nonce = Some(self.get_nonce(from)?);
        self.send_transaction(&tx)
    }

    /// Julia `swap_tokens_uniswap_v3`. The source hard-coded the recipient
    /// as the placeholder `"YOUR_ADDRESS"` and the deadline as
    /// `now + 1200`; both are parameters here.
    #[allow(clippy::too_many_arguments)]
    pub fn swap_tokens_uniswap_v3(
        &self,
        from_token: &str,
        to_token: &str,
        amount: Wei,
        min_output: Wei,
        fee_tier: u32,
        recipient: &str,
        deadline: u64,
    ) -> Result<EthTransactionReceipt, RpcError> {
        // Uniswap V3 SwapRouter contract (from the source).
        let router_address = "0xE592427A0AEce92De3Edee1F18E0157C05861564";
        let swap_abi = HashMap::from([(
            "exactInputSingle".to_string(),
            AbiMethod::new(
                "exactInputSingle((address,address,uint24,address,uint256,uint256,uint256,uint160))",
                &["tuple"],
                &["uint256"],
            ),
        )]);
        let swap_params = AbiValue::Tuple(vec![
            AbiValue::Address(from_token.to_string()),
            AbiValue::Address(to_token.to_string()),
            AbiValue::Uint(fee_tier as u128),
            AbiValue::Address(recipient.to_string()),
            AbiValue::Uint(deadline as u128),
            AbiValue::Uint(amount.0),
            AbiValue::Uint(min_output.0),
            AbiValue::Uint(0), // sqrtPriceLimitX96: no price limit
        ]);
        let call = EthContractCall {
            contract_address: router_address.to_string(),
            method: "exactInputSingle".into(),
            params: vec![swap_params],
            abi: swap_abi,
            from: None,
        };
        let data = encode_function_call(&call.method, &call.params, &call.abi)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?;
        let gas_prices = self.get_eip1559_gas_prices()?;
        let tx = EthTransaction {
            from: recipient.to_string(),
            to: Some(router_address.to_string()),
            value: Wei(0),
            data,
            gas: None,
            max_fee_per_gas: Some(gas_prices.max_fee_per_gas),
            max_priority_fee_per_gas: Some(gas_prices.max_priority_fee_per_gas),
            nonce: None,
            chain_id: self.network.chain_id,
            access_list: None,
        };
        self.send_transaction(&tx)
    }

    /// Julia `get_token_price_chainlink` — returns the `int256` price
    /// (second element of `latestRoundData`).
    pub fn get_token_price_chainlink(&self, price_feed: &str) -> Result<i128, RpcError> {
        let abi = HashMap::from([(
            "latestRoundData".to_string(),
            AbiMethod::new(
                "latestRoundData()",
                &[],
                &["uint80", "int256", "uint256", "uint256", "uint80"],
            ),
        )]);
        let call = EthContractCall {
            contract_address: price_feed.to_string(),
            method: "latestRoundData".into(),
            params: vec![],
            abi,
            from: None,
        };
        match self.call_contract(&call)? {
            DecodedValue::Multiple(vals) => match vals.get(1) {
                Some(DecodedValue::Int(v)) => Ok(*v),
                _ => Err(RpcError::MalformedResponse(
                    "latestRoundData price missing".into(),
                )),
            },
            _ => Err(RpcError::MalformedResponse(
                "latestRoundData did not decode as a tuple".into(),
            )),
        }
    }
}

/// Parse a receipt JSON object (Julia `wait_for_receipt`'s construction).
pub fn parse_receipt(tx_hash: &str, data: &Value) -> Result<EthTransactionReceipt, RpcError> {
    let get_str = |key: &str| -> Result<&str, RpcError> {
        data.get(key)
            .and_then(|v| v.as_str())
            .ok_or_else(|| RpcError::MalformedResponse(format!("receipt missing {key}")))
    };
    Ok(EthTransactionReceipt {
        transaction_hash: tx_hash.to_string(),
        block_number: parse_hex_u64(get_str("blockNumber")?)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?,
        gas_used: parse_hex_u64(get_str("gasUsed")?)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?,
        effective_gas_price: Wei::from_hex(get_str("effectiveGasPrice")?)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?,
        status: get_str("status")? == "0x1",
        contract_address: data
            .get("contractAddress")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        logs: data
            .get("logs")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default(),
        tx_type: data
            .get("type")
            .and_then(|v| v.as_str())
            .map(|s| parse_hex_i64(s).unwrap_or(0) as u64)
            .unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpc::ScriptedTransport;

    fn receipt_json() -> Value {
        serde_json::json!({
            "blockNumber": "0x10",
            "gasUsed": "0x5208",
            "effectiveGasPrice": "0x3b9aca00",
            "status": "0x1",
            "contractAddress": null,
            "logs": [],
            "type": "0x2"
        })
    }

    #[test]
    fn presets_match_source() {
        assert_eq!(ethereum_mainnet().chain_id, 1);
        assert_eq!(ethereum_mainnet().gas_multiplier, 1.2);
        assert_eq!(ethereum_sepolia().chain_id, 11155111);
        assert_eq!(ethereum_goerli().chain_id, 5);
    }

    #[test]
    fn balance_and_nonce_parse_hex() {
        let transport = ScriptedTransport::new(vec![
            serde_json::json!({"result": "0xde0b6b3a7640000"}), // 1 ETH in wei
            serde_json::json!({"result": "0x7"}),
        ]);
        let client = EthereumClient::new(ethereum_mainnet(), transport);
        assert_eq!(
            client.get_balance("0xabc").unwrap(),
            Wei(1_000_000_000_000_000_000)
        );
        assert_eq!(client.get_nonce("0xabc").unwrap(), 7);
    }

    #[test]
    fn eip1559_max_fee_is_double_base_plus_priority() {
        let transport = ScriptedTransport::new(vec![
            serde_json::json!({"result": {"baseFeePerGas": "0x64"}}), // 100
            serde_json::json!({"result": "0xa"}),                     // 10
        ]);
        let client = EthereumClient::new(ethereum_mainnet(), transport);
        let prices = client.get_eip1559_gas_prices().unwrap();
        assert_eq!(prices.max_fee_per_gas, Wei(210));
    }

    #[test]
    fn send_transaction_waits_for_receipt() {
        let transport = ScriptedTransport::new(vec![
            serde_json::json!({"result": "0xhash"}),
            serde_json::json!({"result": null}),
            serde_json::json!({"result": receipt_json()}),
        ]);
        let client = EthereumClient::new(ethereum_mainnet(), transport).with_sleeper(|_| {});
        let tx = EthTransaction {
            from: "0xfrom".into(),
            to: Some("0xto".into()),
            value: Wei(1),
            data: "0x".into(),
            gas: Some(21000),
            max_fee_per_gas: Some(Wei(200)),
            max_priority_fee_per_gas: Some(Wei(10)),
            nonce: Some(3),
            chain_id: 1,
            access_list: None,
        };
        let receipt = client.send_transaction(&tx).unwrap();
        assert_eq!(receipt.block_number, 16);
        assert_eq!(receipt.gas_used, 21000);
        assert!(receipt.status);
        assert_eq!(receipt.tx_type, 2);
    }

    #[test]
    fn node_error_surfaces() {
        let transport = ScriptedTransport::new(vec![serde_json::json!({
            "error": {"message": "insufficient funds"}
        })]);
        let client = EthereumClient::new(ethereum_mainnet(), transport);
        match client.get_balance("0xabc") {
            Err(RpcError::NodeError(m)) => assert_eq!(m, "insufficient funds"),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn backoff_caps_at_ten_seconds() {
        assert!(backoff_delay(1) < Duration::from_secs(2));
        assert_eq!(backoff_delay(50), Duration::from_secs_f64(10.25));
    }
}
