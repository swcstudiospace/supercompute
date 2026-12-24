//! The chain/analytics gateway: the trait surface standing in for the
//! direct `PolygonClient` / `EthereumClient` calls and the undefined
//! on-chain/analytics helpers of the Julia sources.
//!
//! The Julia functions build ABI-encoded contract calls, query gas,
//! submit transactions and read receipts inline. `qr-web3-chains` already
//! models the clients themselves; this trait is the boundary at which
//! qr-defi asks a chain backend to execute a prepared call, deploy a
//! contract, read a call result, or supply the analytics values the
//! source left undefined (`get_supply_apy`, `get_account_data`, …).
//! [`UnavailableGateway`] is the documented stub: every method fails
//! with [`DefiError::Unavailable`]. No method is faked.

use serde_json::Value;

/// Errors returned by qr-defi operations (Julia: `error(...)` / KeyError).
#[derive(Debug, Clone, PartialEq)]
pub enum DefiError {
    /// No chain backend is configured (the documented stub's answer).
    Unavailable(String),
    /// A symbol/asset/currency is missing from a source table (Julia:
    /// `KeyError` from a `Dict` index).
    UnknownKey(String),
    /// A source-level `error("...")` condition.
    Rejected(String),
}

impl std::fmt::Display for DefiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DefiError::Unavailable(m) => write!(f, "chain gateway unavailable: {m}"),
            DefiError::UnknownKey(m) => write!(f, "unknown key: {m}"),
            DefiError::Rejected(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for DefiError {}

/// A submitted transaction's receipt essentials (Julia: the clients'
/// `TransactionReceipt` fields the DeFi/NFT functions actually read).
#[derive(Debug, Clone, PartialEq)]
pub struct GatewayReceipt {
    pub transaction_hash: String,
    pub gas_used: u64,
    /// Set for contract deployments (Julia: `receipt.contract_address`).
    pub contract_address: Option<String>,
}

/// Account data read for a lending-protocol borrower (Julia:
/// `get_account_data`, undefined in the source).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccountData {
    pub available_borrow_capacity: u128,
}

/// Arguments of [`ChainGateway::swap_amm`].
#[derive(Debug, Clone, Copy)]
pub struct AmmSwap<'a> {
    pub path: &'a [String],
    pub amount_in: u128,
    pub min_output: u128,
    pub recipient: &'a str,
    pub deadline: i64,
}

/// Arguments of [`ChainGateway::swap_uniswap_v3`].
#[derive(Debug, Clone, Copy)]
pub struct UniswapV3Swap<'a> {
    pub from_token: &'a str,
    pub to_token: &'a str,
    pub amount: u128,
    pub min_output: u128,
    pub recipient: &'a str,
    pub fee_tier: u32,
}

/// A prepared contract call for
/// [`ChainGateway::send_contract_call_with_gas`].
#[derive(Debug, Clone)]
pub struct ContractCall<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub value: u128,
    pub method: &'a str,
    pub params: Vec<Value>,
}

/// The chain/analytics backend. `network` is the source's network string
/// (`"polygon"` / `"ethereum"`); prepared contract calls carry the target
/// address, method name and JSON-encoded parameters (the ABI encoding
/// itself belongs to `qr-web3-chains`' `abi` module).
pub trait ChainGateway {
    /// Standard AMM swap along `path` (Julia: `swap_amm_tokens`,
    /// undefined in the source).
    fn swap_amm(
        &self,
        network: &str,
        router: &str,
        swap: AmmSwap<'_>,
    ) -> Result<GatewayReceipt, DefiError>;

    /// Uniswap V3 exact-input-single swap (Julia: `swap_uniswap_v3`,
    /// undefined in the source).
    fn swap_uniswap_v3(
        &self,
        network: &str,
        router: &str,
        swap: UniswapV3Swap<'_>,
    ) -> Result<GatewayReceipt, DefiError>;

    /// Execute a prepared contract call as a transaction (the source's
    /// encode → build transaction → `send_transaction` sequence).
    fn send_contract_call(
        &self,
        network: &str,
        from: &str,
        to: &str,
        value: u128,
        method: &str,
        params: Vec<Value>,
    ) -> Result<GatewayReceipt, DefiError>;

    /// [`ChainGateway::send_contract_call`] with an explicit gas limit
    /// (Julia: batch minting builds its transaction with an estimated
    /// limit × 1.5). The default forwards to `send_contract_call`.
    fn send_contract_call_with_gas(
        &self,
        network: &str,
        call: ContractCall<'_>,
        _gas_limit: Option<u64>,
    ) -> Result<GatewayReceipt, DefiError> {
        self.send_contract_call(
            network,
            call.from,
            call.to,
            call.value,
            call.method,
            call.params,
        )
    }

    /// Read-only contract call (Julia: `call_contract`).
    fn call_contract(
        &self,
        network: &str,
        to: &str,
        method: &str,
        params: Vec<Value>,
    ) -> Result<Value, DefiError>;

    /// Deploy a contract (Julia: `deploy_contract`).
    fn deploy_contract(
        &self,
        network: &str,
        bytecode: &str,
        constructor_params: Vec<Value>,
        sender: &str,
    ) -> Result<GatewayReceipt, DefiError>;

    /// Pool reserves for a DEX pair (Julia: `get_pool_reserves`, whose
    /// body is a placeholder returning fixed reserves — see
    /// [`StubGateway`]).
    fn pool_reserves(
        &self,
        network: &str,
        router: &str,
        token_a: &str,
        token_b: &str,
    ) -> Result<(u128, u128), DefiError>;

    /// Estimated gas for a prepared call (Julia: `estimate_gas`, used by
    /// batch minting).
    fn estimate_gas(
        &self,
        network: &str,
        from: &str,
        to: &str,
        method: &str,
        params: Vec<Value>,
    ) -> Result<u64, DefiError>;

    /// Lending account data (Julia: `get_account_data`, undefined).
    fn account_data(
        &self,
        network: &str,
        comptroller: &str,
        user: &str,
    ) -> Result<AccountData, DefiError>;

    /// Current supply APY, percent (Julia: `get_supply_apy`, undefined).
    fn supply_apy(&self, protocol: &str, asset: &str) -> Result<f64, DefiError>;

    /// Current borrow APY, percent (Julia: `get_borrow_apy`, undefined).
    fn borrow_apy(&self, protocol: &str, asset: &str) -> Result<f64, DefiError>;

    /// A borrower's health factor (Julia: `calculate_health_factor`,
    /// undefined).
    fn health_factor(&self, protocol: &str, user: &str) -> Result<f64, DefiError>;

    /// A farm's base APY before boost, percent (Julia:
    /// `get_farm_base_apy`, undefined).
    fn farm_base_apy(&self, protocol: &str) -> Result<f64, DefiError>;

    /// Pending farm rewards (Julia: `get_pending_rewards`, undefined).
    fn pending_rewards(&self, farm_address: &str, staker: &str) -> Result<u128, DefiError>;
}

/// Documented stub gateway: every operation fails with
/// [`DefiError::Unavailable`]. Use a real (or scripted) [`ChainGateway`]
/// for execution.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnavailableGateway;

impl ChainGateway for UnavailableGateway {
    fn swap_amm(
        &self,
        _network: &str,
        _router: &str,
        _swap: AmmSwap<'_>,
    ) -> Result<GatewayReceipt, DefiError> {
        Err(DefiError::Unavailable("swap_amm".into()))
    }
    fn swap_uniswap_v3(
        &self,
        _network: &str,
        _router: &str,
        _swap: UniswapV3Swap<'_>,
    ) -> Result<GatewayReceipt, DefiError> {
        Err(DefiError::Unavailable("swap_uniswap_v3".into()))
    }
    fn send_contract_call(
        &self,
        _network: &str,
        _from: &str,
        _to: &str,
        _value: u128,
        method: &str,
        _params: Vec<Value>,
    ) -> Result<GatewayReceipt, DefiError> {
        Err(DefiError::Unavailable(format!(
            "send_contract_call({method})"
        )))
    }
    fn call_contract(
        &self,
        _network: &str,
        _to: &str,
        method: &str,
        _params: Vec<Value>,
    ) -> Result<Value, DefiError> {
        Err(DefiError::Unavailable(format!("call_contract({method})")))
    }
    fn deploy_contract(
        &self,
        _network: &str,
        _bytecode: &str,
        _constructor_params: Vec<Value>,
        _sender: &str,
    ) -> Result<GatewayReceipt, DefiError> {
        Err(DefiError::Unavailable("deploy_contract".into()))
    }
    fn pool_reserves(
        &self,
        _network: &str,
        _router: &str,
        _token_a: &str,
        _token_b: &str,
    ) -> Result<(u128, u128), DefiError> {
        Err(DefiError::Unavailable("pool_reserves".into()))
    }
    fn estimate_gas(
        &self,
        _network: &str,
        _from: &str,
        _to: &str,
        _method: &str,
        _params: Vec<Value>,
    ) -> Result<u64, DefiError> {
        Err(DefiError::Unavailable("estimate_gas".into()))
    }
    fn account_data(
        &self,
        _network: &str,
        _comptroller: &str,
        _user: &str,
    ) -> Result<AccountData, DefiError> {
        Err(DefiError::Unavailable("account_data".into()))
    }
    fn supply_apy(&self, _protocol: &str, _asset: &str) -> Result<f64, DefiError> {
        Err(DefiError::Unavailable("supply_apy".into()))
    }
    fn borrow_apy(&self, _protocol: &str, _asset: &str) -> Result<f64, DefiError> {
        Err(DefiError::Unavailable("borrow_apy".into()))
    }
    fn health_factor(&self, _protocol: &str, _user: &str) -> Result<f64, DefiError> {
        Err(DefiError::Unavailable("health_factor".into()))
    }
    fn farm_base_apy(&self, _protocol: &str) -> Result<f64, DefiError> {
        Err(DefiError::Unavailable("farm_base_apy".into()))
    }
    fn pending_rewards(&self, _farm_address: &str, _staker: &str) -> Result<u128, DefiError> {
        Err(DefiError::Unavailable("pending_rewards".into()))
    }
}

/// A gateway that reproduces the Julia source's own placeholder
/// behaviour for the one helper the source *does* define as a mock —
/// `get_pool_reserves` returns fixed reserves of 1,000,000 / 2,000,000 —
/// and otherwise behaves like [`UnavailableGateway`].
#[derive(Debug, Default, Clone, Copy)]
pub struct StubGateway;

impl ChainGateway for StubGateway {
    fn pool_reserves(
        &self,
        _network: &str,
        _router: &str,
        _token_a: &str,
        _token_b: &str,
    ) -> Result<(u128, u128), DefiError> {
        // The source's placeholder reserves, verbatim.
        Ok((1_000_000, 2_000_000))
    }
    fn swap_amm(&self, n: &str, r: &str, swap: AmmSwap<'_>) -> Result<GatewayReceipt, DefiError> {
        UnavailableGateway.swap_amm(n, r, swap)
    }
    fn swap_uniswap_v3(
        &self,
        n: &str,
        r: &str,
        swap: UniswapV3Swap<'_>,
    ) -> Result<GatewayReceipt, DefiError> {
        UnavailableGateway.swap_uniswap_v3(n, r, swap)
    }
    fn send_contract_call(
        &self,
        n: &str,
        f: &str,
        t: &str,
        v: u128,
        m: &str,
        p: Vec<Value>,
    ) -> Result<GatewayReceipt, DefiError> {
        UnavailableGateway.send_contract_call(n, f, t, v, m, p)
    }
    fn call_contract(&self, n: &str, t: &str, m: &str, p: Vec<Value>) -> Result<Value, DefiError> {
        UnavailableGateway.call_contract(n, t, m, p)
    }
    fn deploy_contract(
        &self,
        n: &str,
        b: &str,
        p: Vec<Value>,
        s: &str,
    ) -> Result<GatewayReceipt, DefiError> {
        UnavailableGateway.deploy_contract(n, b, p, s)
    }
    fn estimate_gas(
        &self,
        n: &str,
        f: &str,
        t: &str,
        m: &str,
        p: Vec<Value>,
    ) -> Result<u64, DefiError> {
        UnavailableGateway.estimate_gas(n, f, t, m, p)
    }
    fn account_data(&self, n: &str, c: &str, u: &str) -> Result<AccountData, DefiError> {
        UnavailableGateway.account_data(n, c, u)
    }
    fn supply_apy(&self, p: &str, a: &str) -> Result<f64, DefiError> {
        UnavailableGateway.supply_apy(p, a)
    }
    fn borrow_apy(&self, p: &str, a: &str) -> Result<f64, DefiError> {
        UnavailableGateway.borrow_apy(p, a)
    }
    fn health_factor(&self, p: &str, u: &str) -> Result<f64, DefiError> {
        UnavailableGateway.health_factor(p, u)
    }
    fn farm_base_apy(&self, p: &str) -> Result<f64, DefiError> {
        UnavailableGateway.farm_base_apy(p)
    }
    fn pending_rewards(&self, f: &str, s: &str) -> Result<u128, DefiError> {
        UnavailableGateway.pending_rewards(f, s)
    }
}

/// Explorer base URL for a source network string, taken from the
/// `qr-web3-chains` mainnet presets (the only networks the Julia DeFi /
/// NFT functions ever select).
pub fn explorer_url(network: &str) -> String {
    if network == "polygon" {
        qr_web3_chains::polygon_mainnet().explorer_url
    } else {
        qr_web3_chains::ethereum_mainnet().explorer_url
    }
}

/// Current Unix time in seconds (Julia: `time()` / `now()`).
pub fn now_epoch_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_gateway_fails_loudly() {
        let g = UnavailableGateway;
        assert!(matches!(
            g.pool_reserves("polygon", "r", "a", "b"),
            Err(DefiError::Unavailable(_))
        ));
        assert!(matches!(
            g.supply_apy("Aave V3", "USDC"),
            Err(DefiError::Unavailable(_))
        ));
    }

    #[test]
    fn stub_gateway_matches_source_placeholder_reserves() {
        let g = StubGateway;
        assert_eq!(
            g.pool_reserves("polygon", "r", "a", "b").unwrap(),
            (1_000_000, 2_000_000)
        );
        assert!(g
            .send_contract_call("polygon", "f", "t", 0, "m", vec![])
            .is_err());
    }

    #[test]
    fn explorer_urls_come_from_web3_chains_presets() {
        assert_eq!(explorer_url("polygon"), "https://polygonscan.com");
        assert_eq!(explorer_url("ethereum"), "https://etherscan.io");
    }
}
