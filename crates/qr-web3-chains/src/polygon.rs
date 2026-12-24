//! Port of `010_function-patterns/lib/polygon_client.jl` (module `PolygonClient`).
//!
//! Legacy (pre-EIP-1559) gas model: `gas_price` on the transaction, a 10%
//! buffer on `eth_gasPrice`, a 20% buffer on gas estimates, and the
//! `optimize_gas` priority multipliers — all as in the source. Transport and
//! receipt polling follow the same pattern as [`crate::ethereum`].

use std::collections::HashMap;
use std::time::Duration;

use serde_json::{Map, Value};

use crate::abi::{
    decode_result, encode_function_call, encode_parameters, AbiMethod, AbiValue, DecodedValue, Wei,
};
use crate::rpc::{result_field, rpc_call, RpcError, RpcTransport};

/// Julia `PolygonNetwork`.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonNetwork {
    pub name: String,
    pub chain_id: u64,
    pub rpc_url: String,
    pub explorer_url: String,
    pub native_token: String,
    pub decimals: u32,
}

/// Julia `POLYGON_MAINNET`.
pub fn polygon_mainnet() -> PolygonNetwork {
    PolygonNetwork {
        name: "Polygon Mainnet".into(),
        chain_id: 137,
        rpc_url: "https://polygon-rpc.com".into(),
        explorer_url: "https://polygonscan.com".into(),
        native_token: "MATIC".into(),
        decimals: 18,
    }
}

/// Julia `POLYGON_TESTNET` (Mumbai).
pub fn polygon_testnet() -> PolygonNetwork {
    PolygonNetwork {
        name: "Polygon Mumbai".into(),
        chain_id: 80001,
        rpc_url: "https://rpc-mumbai.maticvigil.com".into(),
        explorer_url: "https://mumbai.polygonscan.com".into(),
        native_token: "MATIC".into(),
        decimals: 18,
    }
}

/// Julia `Transaction` (legacy gas price model).
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonTransaction {
    pub from: String,
    pub to: Option<String>,
    pub value: Wei,
    pub data: String,
    pub gas: Option<u64>,
    pub gas_price: Option<Wei>,
    pub nonce: Option<u64>,
    pub chain_id: u64,
}

/// Julia `ContractCall` (no `from` field in the Polygon source).
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonContractCall {
    pub contract_address: String,
    pub method: String,
    pub params: Vec<AbiValue>,
    pub abi: HashMap<String, AbiMethod>,
}

/// Julia `TransactionReceipt`.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonTransactionReceipt {
    pub transaction_hash: String,
    pub block_number: u64,
    pub gas_used: u64,
    pub status: bool,
    pub contract_address: Option<String>,
    pub logs: Vec<Value>,
}

/// Gas price priority for [`PolygonClient::optimize_gas`] (the source
/// hard-codes `"standard"`; the levels and multipliers are the source's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GasPriority {
    Slow,     // 0.9×
    Standard, // 1.0×
    Fast,     // 1.5×
}

/// Polygon client bound to a network and a transport.
pub struct PolygonClient<T: RpcTransport> {
    pub network: PolygonNetwork,
    pub transport: T,
    sleeper: Box<dyn Fn(Duration)>,
    next_id: std::cell::Cell<u64>,
}

impl<T: RpcTransport> PolygonClient<T> {
    pub fn new(network: PolygonNetwork, transport: T) -> Self {
        PolygonClient {
            network,
            transport,
            sleeper: Box::new(std::thread::sleep),
            next_id: std::cell::Cell::new(1),
        }
    }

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

    /// Julia `get_gas_price` — node price plus a 10% buffer
    /// (source: `base_price * 11 ÷ 10`).
    pub fn get_gas_price(&self) -> Result<Wei, RpcError> {
        let response = self.call("eth_gasPrice", serde_json::json!([]))?;
        let hex = result_field(&response)?
            .as_str()
            .ok_or_else(|| RpcError::MalformedResponse("gas price not a string".into()))?;
        let base = Wei::from_hex(hex).map_err(|e| RpcError::MalformedResponse(e.to_string()))?;
        Ok(Wei(base.0 * 11 / 10))
    }

    /// Julia `estimate_gas` — node estimate plus a 20% buffer
    /// (source: `base_gas * 12 ÷ 10`).
    pub fn estimate_gas(&self, tx: &PolygonTransaction) -> Result<u64, RpcError> {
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
        let response = self.call("eth_estimateGas", Value::Array(vec![Value::Object(obj)]))?;
        let hex = result_field(&response)?
            .as_str()
            .ok_or_else(|| RpcError::MalformedResponse("gas estimate not a string".into()))?;
        let base = crate::abi::parse_hex_u64(hex)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?;
        Ok(base * 12 / 10)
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
        crate::abi::parse_hex_u64(hex).map_err(|e| RpcError::MalformedResponse(e.to_string()))
    }

    /// Julia `send_transaction`.
    pub fn send_transaction(
        &self,
        tx: &PolygonTransaction,
    ) -> Result<PolygonTransactionReceipt, RpcError> {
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
        if let Some(price) = tx.gas_price {
            obj.insert("gasPrice".into(), Value::String(price.to_hex()));
        }
        if let Some(nonce) = tx.nonce {
            obj.insert("nonce".into(), Value::String(format!("0x{nonce:x}")));
        }
        obj.insert(
            "chainId".into(),
            Value::String(format!("0x{:x}", tx.chain_id)),
        );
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

    /// Julia `wait_for_receipt` — 60 attempts, 1 second apart.
    pub fn wait_for_receipt(&self, tx_hash: &str) -> Result<PolygonTransactionReceipt, RpcError> {
        for _ in 1..=60 {
            let response = self.call("eth_getTransactionReceipt", serde_json::json!([tx_hash]))?;
            if let Some(receipt) = response.get("result").filter(|r| !r.is_null()) {
                return parse_receipt(tx_hash, receipt);
            }
            (self.sleeper)(Duration::from_secs(1));
        }
        Err(RpcError::Timeout(tx_hash.to_string()))
    }

    /// Julia `call_contract`.
    pub fn call_contract(&self, call: &PolygonContractCall) -> Result<DecodedValue, RpcError> {
        let data = encode_function_call(&call.method, &call.params, &call.abi)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?;
        let mut obj = Map::new();
        obj.insert("to".into(), Value::String(call.contract_address.clone()));
        obj.insert("data".into(), Value::String(data));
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
    ) -> Result<PolygonTransactionReceipt, RpcError> {
        let encoded_params = encode_parameters(constructor_params);
        let mut tx = PolygonTransaction {
            from: from.to_string(),
            to: None,
            value: Wei(0),
            data: format!("{bytecode}{encoded_params}"),
            gas: None,
            gas_price: None,
            nonce: None,
            chain_id: self.network.chain_id,
        };
        tx.gas = Some(self.estimate_gas(&tx)?);
        tx.gas_price = Some(self.get_gas_price()?);
        tx.nonce = Some(self.get_nonce(from)?);
        self.send_transaction(&tx)
    }

    /// Julia `swap_tokens` (QuickSwap-style `swapExactTokensForTokens`).
    /// The source hard-coded the recipient as `"YOUR_ADDRESS"` and the
    /// deadline as `now + 1200`; both are parameters here. As in the source,
    /// no ERC-20 approval transaction is sent first.
    #[allow(clippy::too_many_arguments)]
    pub fn swap_tokens(
        &self,
        from_token: &str,
        to_token: &str,
        amount: Wei,
        min_output: Wei,
        router: &str,
        recipient: &str,
        deadline: u64,
    ) -> Result<PolygonTransactionReceipt, RpcError> {
        let swap_abi = HashMap::from([(
            "swapExactTokensForTokens".to_string(),
            AbiMethod::new(
                "swapExactTokensForTokens(uint256,uint256,address[],address,uint256)",
                &["uint256", "uint256", "address[]", "address", "uint256"],
                &["uint256[]"],
            ),
        )]);
        let call = PolygonContractCall {
            contract_address: router.to_string(),
            method: "swapExactTokensForTokens".into(),
            params: vec![
                AbiValue::Uint(amount.0),
                AbiValue::Uint(min_output.0),
                AbiValue::AddressArray(vec![from_token.to_string(), to_token.to_string()]),
                AbiValue::Address(recipient.to_string()),
                AbiValue::Uint(deadline as u128),
            ],
            abi: swap_abi,
        };
        let data = encode_function_call(&call.method, &call.params, &call.abi)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?;
        let tx = PolygonTransaction {
            from: recipient.to_string(),
            to: Some(router.to_string()),
            value: Wei(0),
            data,
            gas: None,
            gas_price: None,
            nonce: None,
            chain_id: self.network.chain_id,
        };
        self.send_transaction(&tx)
    }

    /// Julia `get_token_price` — Chainlink `latestAnswer`.
    pub fn get_token_price(&self, _token: &str, oracle: &str) -> Result<i128, RpcError> {
        let abi = HashMap::from([(
            "latestAnswer".to_string(),
            AbiMethod::new("latestAnswer()", &[], &["int256"]),
        )]);
        let call = PolygonContractCall {
            contract_address: oracle.to_string(),
            method: "latestAnswer".into(),
            params: vec![],
            abi,
        };
        match self.call_contract(&call)? {
            DecodedValue::Int(v) => Ok(v),
            _ => Err(RpcError::MalformedResponse(
                "latestAnswer did not decode as int256".into(),
            )),
        }
    }

    /// Julia `optimize_gas` — reprice and re-estimate a transaction.
    /// Multipliers are the source's 0.9 / 1.0 / 1.5, applied as exact
    /// rationals (9/10, 1, 3/2) with floor, matching `floor(base * mult)`.
    pub fn optimize_gas(
        &self,
        tx: &PolygonTransaction,
        priority: GasPriority,
    ) -> Result<PolygonTransaction, RpcError> {
        let base_fee = self.get_gas_price()?;
        let optimal = match priority {
            GasPriority::Slow => base_fee.0 * 9 / 10,
            GasPriority::Standard => base_fee.0,
            GasPriority::Fast => base_fee.0 * 3 / 2,
        };
        let estimated_gas = self.estimate_gas(tx)?;
        Ok(PolygonTransaction {
            from: tx.from.clone(),
            to: tx.to.clone(),
            value: tx.value,
            data: tx.data.clone(),
            gas: Some(estimated_gas),
            gas_price: Some(Wei(optimal)),
            nonce: tx.nonce,
            chain_id: tx.chain_id,
        })
    }
}

/// Parse a receipt JSON object (Julia `wait_for_receipt`'s construction).
pub fn parse_receipt(tx_hash: &str, data: &Value) -> Result<PolygonTransactionReceipt, RpcError> {
    let get_str = |key: &str| -> Result<&str, RpcError> {
        data.get(key)
            .and_then(|v| v.as_str())
            .ok_or_else(|| RpcError::MalformedResponse(format!("receipt missing {key}")))
    };
    Ok(PolygonTransactionReceipt {
        transaction_hash: tx_hash.to_string(),
        block_number: crate::abi::parse_hex_u64(get_str("blockNumber")?)
            .map_err(|e| RpcError::MalformedResponse(e.to_string()))?,
        gas_used: crate::abi::parse_hex_u64(get_str("gasUsed")?)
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpc::ScriptedTransport;

    #[test]
    fn presets_match_source() {
        assert_eq!(polygon_mainnet().chain_id, 137);
        assert_eq!(polygon_mainnet().native_token, "MATIC");
        assert_eq!(polygon_testnet().chain_id, 80001);
        assert_eq!(polygon_testnet().name, "Polygon Mumbai");
    }

    #[test]
    fn gas_price_has_ten_percent_buffer() {
        let transport = ScriptedTransport::new(vec![serde_json::json!({"result": "0x64"})]); // 100
        let client = PolygonClient::new(polygon_mainnet(), transport);
        assert_eq!(client.get_gas_price().unwrap(), Wei(110));
    }

    #[test]
    fn estimate_gas_has_twenty_percent_buffer() {
        let transport = ScriptedTransport::new(vec![serde_json::json!({"result": "0x5208"})]); // 21000
        let client = PolygonClient::new(polygon_mainnet(), transport);
        let tx = PolygonTransaction {
            from: "0xa".into(),
            to: Some("0xb".into()),
            value: Wei(0),
            data: "0x".into(),
            gas: None,
            gas_price: None,
            nonce: None,
            chain_id: 137,
        };
        assert_eq!(client.estimate_gas(&tx).unwrap(), 25200);
    }

    #[test]
    fn deploy_flow_uses_estimate_price_nonce() {
        let receipt = serde_json::json!({
            "blockNumber": "0x1", "gasUsed": "0x100", "status": "0x1",
            "contractAddress": "0xcontract", "logs": []
        });
        let transport = ScriptedTransport::new(vec![
            serde_json::json!({"result": "0x5208"}), // estimateGas
            serde_json::json!({"result": "0x64"}),   // gasPrice
            serde_json::json!({"result": "0x2"}),    // nonce
            serde_json::json!({"result": "0xhash"}), // send
            serde_json::json!({"result": receipt}),
        ]);
        let client = PolygonClient::new(polygon_mainnet(), transport).with_sleeper(|_| {});
        let receipt = client.deploy_contract("0x6000", &[], "0xfrom").unwrap();
        assert_eq!(receipt.contract_address.as_deref(), Some("0xcontract"));
        assert!(receipt.status);
    }
}
