//! Port of `010_function-patterns/lib/defi_protocols.jl`
//! (module `DeFiProtocols`).
//!
//! Protocol configs, position types and the DEX / lending / yield-farm
//! operations. Chain execution goes through [`crate::gateway::ChainGateway`];
//! the result dictionaries of the Julia functions become `serde_json`
//! objects with the same keys (amounts as JSON numbers via `u128` →
//! string where they can exceed JSON's exact integer range is *not*
//! done — the source returns raw `BigInt`s in a Dict that JSON3 would
//! serialise as numbers, and the port does the same).

use std::collections::HashMap;

use serde_json::{json, Value};

use crate::gateway::{now_epoch_secs, AmmSwap, ChainGateway, DefiError, UniswapV3Swap};

/// Julia `abstract type DeFiProtocol end` — the shared surface of the
/// three protocol structs.
pub trait ProtocolConfig {
    fn name(&self) -> &str;
    fn network(&self) -> &str;
}

/// Julia `DEX <: DeFiProtocol`.
#[derive(Debug, Clone, PartialEq)]
pub struct Dex {
    pub name: String,
    pub router_address: String,
    pub factory_address: String,
    pub network: String,
    pub fee_tiers: Vec<u32>,
    pub supports_multi_hop: bool,
}

impl ProtocolConfig for Dex {
    fn name(&self) -> &str {
        &self.name
    }
    fn network(&self) -> &str {
        &self.network
    }
}

/// Julia `LendingProtocol <: DeFiProtocol`.
#[derive(Debug, Clone, PartialEq)]
pub struct LendingProtocol {
    pub name: String,
    pub comptroller_address: String,
    pub ctoken_addresses: HashMap<String, String>,
    pub network: String,
    pub liquidation_threshold: f64,
    pub base_rate: f64,
}

impl ProtocolConfig for LendingProtocol {
    fn name(&self) -> &str {
        &self.name
    }
    fn network(&self) -> &str {
        &self.network
    }
}

/// Julia `YieldFarm <: DeFiProtocol`.
#[derive(Debug, Clone, PartialEq)]
pub struct YieldFarm {
    pub name: String,
    pub farm_address: String,
    pub reward_token: String,
    pub network: String,
    pub lock_periods: Vec<i64>,
    pub boost_multipliers: Vec<f64>,
}

impl ProtocolConfig for YieldFarm {
    fn name(&self) -> &str {
        &self.name
    }
    fn network(&self) -> &str {
        &self.network
    }
}

/// Julia `LiquidityPool`.
#[derive(Debug, Clone, PartialEq)]
pub struct LiquidityPool {
    pub protocol: String,
    pub token_a: String,
    pub token_b: String,
    pub reserve_a: u128,
    pub reserve_b: u128,
    pub total_supply: u128,
    pub fee_tier: u32,
    pub apy: f64,
}

/// Julia `YieldFarmPosition`.
#[derive(Debug, Clone, PartialEq)]
pub struct YieldFarmPosition {
    pub farm_address: String,
    pub staked_amount: u128,
    pub reward_token: String,
    pub pending_rewards: u128,
    pub apy: f64,
    /// Epoch seconds (Julia: `Union{DateTime,Nothing}`).
    pub lock_end_time: Option<i64>,
    pub boost_multiplier: f64,
}

/// Julia `LendingPosition`.
#[derive(Debug, Clone, PartialEq)]
pub struct LendingPosition {
    pub protocol: String,
    pub asset: String,
    pub supplied_amount: u128,
    pub borrowed_amount: u128,
    pub supply_apy: f64,
    pub borrow_apy: f64,
    pub health_factor: f64,
    pub liquidation_price: u128,
}

// ============================================================================
// Protocol configurations (the source's consts, verbatim values)
// ============================================================================

/// Julia `QUICKSWAP` — QuickSwap on Polygon.
pub fn quickswap() -> Dex {
    Dex {
        name: "QuickSwap".into(),
        router_address: "0xa5E0829CaCEd8fFDD4De3c43696c57F7D7A678ff".into(),
        factory_address: "0x5757371414417b8C6CAad45bAeF941aBc7d3Ab32".into(),
        network: "polygon".into(),
        fee_tiers: vec![30],
        supports_multi_hop: true,
    }
}

/// Julia `SUSHISWAP_POLYGON`.
pub fn sushiswap_polygon() -> Dex {
    Dex {
        name: "SushiSwap".into(),
        router_address: "0x1b02dA8Cb0d097eB8D57A175b88c7D8b47997506".into(),
        factory_address: "0xc35DADB65012eC5796536bD9864eD8773aBc74C4".into(),
        network: "polygon".into(),
        fee_tiers: vec![30],
        supports_multi_hop: true,
    }
}

/// Julia `SUSHISWAP_ETHEREUM`.
pub fn sushiswap_ethereum() -> Dex {
    Dex {
        name: "SushiSwap".into(),
        router_address: "0xd9e1cE17f2641f24aE83637ab66a2cca9C378B9F".into(),
        factory_address: "0xC0AEe478e3658e2610c5F7A4A2E1777cE9e4f2Ac".into(),
        network: "ethereum".into(),
        fee_tiers: vec![30],
        supports_multi_hop: true,
    }
}

/// Julia `UNISWAP_V3` — Uniswap V3 on Ethereum.
pub fn uniswap_v3() -> Dex {
    Dex {
        name: "Uniswap V3".into(),
        router_address: "0xE592427A0AEce92De3Edee1F18E0157C05861564".into(),
        factory_address: "0x1F98431c8aD98523631AE4a59f267346ea31F984".into(),
        network: "ethereum".into(),
        fee_tiers: vec![100, 500, 3000, 10000],
        supports_multi_hop: true,
    }
}

/// Julia `AAVE_V3_POLYGON` — Aave V3 on Polygon.
pub fn aave_v3_polygon() -> LendingProtocol {
    LendingProtocol {
        name: "Aave V3".into(),
        comptroller_address: "0xa97684ead0e402dC232d5A977953DF7ECBaB3CDb".into(),
        ctoken_addresses: HashMap::from([
            (
                "USDC".into(),
                "0x625E7708f30cA75bfd92586e17077590C60eb4cD".into(),
            ),
            (
                "USDT".into(),
                "0x6ab707Aca953eDAeFBc4fD23bA73294241490620".into(),
            ),
            (
                "DAI".into(),
                "0x82E64f49Ed5EC1bC6e43DAD4FC8Af9bb3A2312EE".into(),
            ),
            (
                "WMATIC".into(),
                "0x6d80113e533a2C0fe82EaBD35f1875DcEA89Ea97".into(),
            ),
            (
                "WETH".into(),
                "0xe50fA9b3c56FfB159cB0FCA61F5c9D750e8128c8".into(),
            ),
        ]),
        network: "polygon".into(),
        liquidation_threshold: 0.825,
        base_rate: 0.02,
    }
}

/// Julia `CURVE_ETHEREUM` — Curve Finance on Ethereum.
pub fn curve_ethereum() -> YieldFarm {
    YieldFarm {
        name: "Curve Finance".into(),
        farm_address: "0xD533a949740bb3306d119CC777fa900bA034cd52".into(),
        reward_token: "CRV".into(),
        network: "ethereum".into(),
        lock_periods: vec![0, 86400, 604800, 31536000],
        boost_multipliers: vec![1.0, 1.5, 2.0, 4.0],
    }
}

// ============================================================================
// DEX functions
// ============================================================================

/// Julia `get_optimal_path` — the source's simplified path finding
/// returns the direct pair.
pub fn get_optimal_path(
    _protocol: &Dex,
    from_token: &str,
    to_token: &str,
    _amount: u128,
) -> Vec<String> {
    vec![from_token.to_string(), to_token.to_string()]
}

/// Julia `swap_tokens` — swap on a DEX with slippage protection
/// (`min_output`). Uniswap V3 routes to the V3 exact-input-single call
/// with the source's hard-coded 3000 fee tier; everything else uses the
/// standard AMM path with a 20-minute deadline.
pub fn swap_tokens(
    gateway: &dyn ChainGateway,
    protocol: &Dex,
    from_token: &str,
    to_token: &str,
    amount: u128,
    min_output: u128,
    recipient: &str,
) -> Result<Value, DefiError> {
    let path = get_optimal_path(protocol, from_token, to_token, amount);
    let deadline = now_epoch_secs() + 1200;
    let receipt = if protocol.name == "Uniswap V3" {
        gateway.swap_uniswap_v3(
            &protocol.network,
            &protocol.router_address,
            UniswapV3Swap {
                from_token,
                to_token,
                amount,
                min_output,
                recipient,
                fee_tier: 3000,
            },
        )?
    } else {
        gateway.swap_amm(
            &protocol.network,
            &protocol.router_address,
            AmmSwap {
                path: &path,
                amount_in: amount,
                min_output,
                recipient,
                deadline,
            },
        )?
    };
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "path": path,
        "amount": amount,
        "min_output": min_output,
        "recipient": recipient,
        "deadline": deadline,
        "gas_used": receipt.gas_used,
    }))
}

/// Julia `calculate_optimal_liquidity_amounts` — ratio-preserving
/// amounts with slippage-scaled minimums.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OptimalAmounts {
    pub amount_a: u128,
    pub amount_b: u128,
    pub min_a: u128,
    pub min_b: u128,
}

pub fn calculate_optimal_liquidity_amounts(
    amount_a: u128,
    amount_b: u128,
    reserve_a: u128,
    reserve_b: u128,
    slippage: f64,
) -> OptimalAmounts {
    let ratio = reserve_b as f64 / reserve_a as f64;
    let optimal_b = (amount_a as f64 * ratio).floor() as u128;
    if optimal_b <= amount_b {
        OptimalAmounts {
            amount_a,
            amount_b: optimal_b,
            min_a: (amount_a as f64 * (1.0 - slippage)).floor() as u128,
            min_b: (optimal_b as f64 * (1.0 - slippage)).floor() as u128,
        }
    } else {
        let optimal_a = (amount_b as f64 / ratio).floor() as u128;
        OptimalAmounts {
            amount_a: optimal_a,
            amount_b,
            min_a: (optimal_a as f64 * (1.0 - slippage)).floor() as u128,
            min_b: (amount_b as f64 * (1.0 - slippage)).floor() as u128,
        }
    }
}

/// Pool share of a liquidity deposit. The Julia source calls
/// `calculate_pool_share` without defining it; this is the standard AMM
/// definition — the depositor's fraction of post-deposit reserves,
/// measured on the token-A side.
pub fn calculate_pool_share(amount_a_used: u128, reserve_a: u128) -> f64 {
    amount_a_used as f64 / (reserve_a + amount_a_used) as f64
}

/// Julia `add_liquidity` — add liquidity at the pool's ratio with 1%
/// slippage tolerance.
pub fn add_liquidity(
    gateway: &dyn ChainGateway,
    protocol: &Dex,
    token_a: &str,
    token_b: &str,
    amount_a: u128,
    amount_b: u128,
    recipient: &str,
) -> Result<Value, DefiError> {
    let (reserve_a, reserve_b) = gateway.pool_reserves(
        &protocol.network,
        &protocol.router_address,
        token_a,
        token_b,
    )?;
    let optimal =
        calculate_optimal_liquidity_amounts(amount_a, amount_b, reserve_a, reserve_b, 0.01);
    let deadline = now_epoch_secs() + 1200;
    let receipt = gateway.send_contract_call(
        &protocol.network,
        recipient,
        &protocol.router_address,
        0,
        "addLiquidity",
        vec![
            json!(token_a),
            json!(token_b),
            json!(optimal.amount_a),
            json!(optimal.amount_b),
            json!(optimal.min_a),
            json!(optimal.min_b),
            json!(recipient),
            json!(deadline),
        ],
    )?;
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "liquidity_tokens": "LP tokens received",
        "amount_a_used": optimal.amount_a,
        "amount_b_used": optimal.amount_b,
        "pool_share": calculate_pool_share(optimal.amount_a, reserve_a),
    }))
}

/// Julia `get_pool_info` is exported but undefined in the source; the
/// closest defined read is `get_pool_reserves`, surfaced here as a
/// [`LiquidityPool`] built from the gateway's reserves. `apy` is filled
/// from [`estimate_apy`]'s DEX estimate, as the source's own estimator
/// is the only APY source it defines.
pub fn get_pool_info(
    gateway: &dyn ChainGateway,
    protocol: &Dex,
    token_a: &str,
    token_b: &str,
    fee_tier: u32,
) -> Result<LiquidityPool, DefiError> {
    let (reserve_a, reserve_b) = gateway.pool_reserves(
        &protocol.network,
        &protocol.router_address,
        token_a,
        token_b,
    )?;
    Ok(LiquidityPool {
        protocol: protocol.name.clone(),
        token_a: token_a.to_string(),
        token_b: token_b.to_string(),
        reserve_a,
        reserve_b,
        total_supply: reserve_a + reserve_b,
        fee_tier,
        apy: estimate_apy(&protocol.name, token_a),
    })
}

// ============================================================================
// Lending functions
// ============================================================================

/// Daily earnings at an APY percent. The Julia source calls
/// `calculate_daily_earnings` / `calculate_daily_interest` /
/// `calculate_daily_rewards` without defining them; the standard
/// definition (amount × APY% / 365) is used for all three.
pub fn calculate_daily_amount(amount: u128, apy_percent: f64) -> f64 {
    amount as f64 * apy_percent / 100.0 / 365.0
}

/// Julia `supply_lending` — supply an asset to a lending protocol.
pub fn supply_lending(
    gateway: &dyn ChainGateway,
    protocol: &LendingProtocol,
    asset: &str,
    amount: u128,
    supplier: &str,
) -> Result<Value, DefiError> {
    let ctoken_address = protocol
        .ctoken_addresses
        .get(asset)
        .ok_or_else(|| DefiError::UnknownKey(format!("ctoken for asset {asset}")))?
        .clone();
    let asset_address = get_token_address(asset, &protocol.network)?;
    let receipt = gateway.send_contract_call(
        &protocol.network,
        supplier,
        &protocol.comptroller_address,
        0,
        "supply",
        vec![
            json!(asset_address),
            json!(amount),
            json!(supplier),
            json!(0),
        ],
    )?;
    let supply_apy = gateway.supply_apy(&protocol.name, asset)?;
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "supplied_amount": amount,
        "supply_apy": supply_apy,
        "estimated_daily_earnings": calculate_daily_amount(amount, supply_apy),
        "ctoken_address": ctoken_address,
    }))
}

/// Julia `borrow_asset` — borrow against supplied collateral; errors
/// with the source's message when the amount exceeds the account's
/// available borrow capacity.
pub fn borrow_asset(
    gateway: &dyn ChainGateway,
    protocol: &LendingProtocol,
    asset: &str,
    amount: u128,
    borrower: &str,
) -> Result<Value, DefiError> {
    let account =
        gateway.account_data(&protocol.network, &protocol.comptroller_address, borrower)?;
    if amount > account.available_borrow_capacity {
        return Err(DefiError::Rejected(
            "Insufficient collateral for borrow amount".into(),
        ));
    }
    let asset_address = get_token_address(asset, &protocol.network)?;
    let receipt = gateway.send_contract_call(
        &protocol.network,
        borrower,
        &protocol.comptroller_address,
        0,
        "borrow",
        vec![
            json!(asset_address),
            json!(amount),
            json!(2),
            json!(0),
            json!(borrower),
        ],
    )?;
    let borrow_apy = gateway.borrow_apy(&protocol.name, asset)?;
    let health_factor = gateway.health_factor(&protocol.name, borrower)?;
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "borrowed_amount": amount,
        "borrow_apy": borrow_apy,
        "health_factor": health_factor,
        "liquidation_threshold": protocol.liquidation_threshold,
        "estimated_daily_interest": calculate_daily_amount(amount, borrow_apy),
    }))
}

// ============================================================================
// Yield farming functions
// ============================================================================

/// The boost multiplier for a lock period (Julia: `findfirst` over
/// `lock_periods`, defaulting to 1.0).
pub fn boost_multiplier_for(protocol: &YieldFarm, lock_period: i64) -> f64 {
    protocol
        .lock_periods
        .iter()
        .position(|&p| p == lock_period)
        .map(|i| protocol.boost_multipliers[i])
        .unwrap_or(1.0)
}

/// Julia `stake_yield_farm` — stake with an optional lock period.
pub fn stake_yield_farm(
    gateway: &dyn ChainGateway,
    protocol: &YieldFarm,
    amount: u128,
    lock_period: i64,
    staker: &str,
) -> Result<Value, DefiError> {
    let boost_multiplier = boost_multiplier_for(protocol, lock_period);
    let receipt = gateway.send_contract_call(
        &protocol.network,
        staker,
        &protocol.farm_address,
        0,
        "stake",
        vec![json!(amount), json!(lock_period)],
    )?;
    let base_apy = gateway.farm_base_apy(&protocol.name)?;
    let boosted_apy = base_apy * boost_multiplier;
    let lock_end_time = if lock_period > 0 {
        Some(now_epoch_secs() + lock_period)
    } else {
        None
    };
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "staked_amount": amount,
        "lock_period": lock_period,
        "boost_multiplier": boost_multiplier,
        "apy": boosted_apy,
        "lock_end_time": lock_end_time,
        "estimated_daily_rewards": calculate_daily_amount(amount, boosted_apy),
        "reward_token": protocol.reward_token,
    }))
}

/// Julia `claim_rewards` — claim pending farm rewards; a zero balance
/// short-circuits with the source's `no_rewards` status dictionary.
pub fn claim_rewards(
    gateway: &dyn ChainGateway,
    protocol: &YieldFarm,
    staker: &str,
) -> Result<Value, DefiError> {
    let pending_rewards = gateway.pending_rewards(&protocol.farm_address, staker)?;
    if pending_rewards == 0 {
        return Ok(json!({
            "status": "no_rewards",
            "message": "No pending rewards to claim",
        }));
    }
    let receipt = gateway.send_contract_call(
        &protocol.network,
        staker,
        &protocol.farm_address,
        0,
        "claimRewards",
        vec![],
    )?;
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "rewards_claimed": pending_rewards,
        "reward_token": protocol.reward_token,
        "gas_used": receipt.gas_used,
    }))
}

// ============================================================================
// Utility functions
// ============================================================================

/// Julia `calculate_impermanent_loss` — impermanent loss percentage
/// for a price move from `initial_price` to `current_price`.
pub fn calculate_impermanent_loss(initial_price: f64, current_price: f64) -> f64 {
    let price_ratio = current_price / initial_price;
    let il_multiplier = 2.0 * price_ratio.sqrt() / (1.0 + price_ratio);
    (1.0 - il_multiplier) * 100.0
}

/// Julia `estimate_apy` — the source's estimated APYs (its comment:
/// "For now, returning estimated values").
pub fn estimate_apy(protocol: &str, pool_or_asset: &str) -> f64 {
    if ["QuickSwap", "SushiSwap", "Uniswap V3"].contains(&protocol) {
        estimate_dex_apy(protocol, pool_or_asset)
    } else if ["Aave V3", "Compound"].contains(&protocol) {
        estimate_lending_apy(protocol, pool_or_asset)
    } else if ["Curve Finance", "Convex Finance"].contains(&protocol) {
        estimate_yield_farm_apy(protocol, pool_or_asset)
    } else {
        0.0
    }
}

/// Julia `estimate_dex_apy` — base fee APY + incentive APY.
pub fn estimate_dex_apy(_protocol: &str, _pool: &str) -> f64 {
    12.5 + 8.3
}

/// Julia `estimate_lending_apy` — per-asset table, default 2.0.
pub fn estimate_lending_apy(_protocol: &str, asset: &str) -> f64 {
    match asset {
        "USDC" => 2.8,
        "USDT" => 3.1,
        "DAI" => 2.9,
        "ETH" => 1.5,
        "MATIC" => 4.2,
        "BTC" => 0.8,
        _ => 2.0,
    }
}

/// Julia `estimate_yield_farm_apy`.
pub fn estimate_yield_farm_apy(_protocol: &str, _farm: &str) -> f64 {
    45.7
}

/// Julia `get_token_address` — the source's token address tables.
/// Unknown network/symbol pairs are [`DefiError::UnknownKey`] (Julia:
/// `KeyError`).
pub fn get_token_address(symbol: &str, network: &str) -> Result<String, DefiError> {
    let table: &[(&str, &str)] = match network {
        "polygon" => &[
            ("USDC", "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174"),
            ("USDT", "0xc2132D05D31c914a87C6611C10748AEb04B58e8F"),
            ("DAI", "0x8f3Cf7ad23Cd3CaDbD9735AFf958023239c6A063"),
            ("WMATIC", "0x0d500B1d8E8eF31E21C99d1Db9A6444d3ADf1270"),
            ("WETH", "0x7ceB23fD6bC0adD59E62ac25578270cFf1b9f619"),
        ],
        "ethereum" => &[
            ("USDC", "0xA0b86a33E6441E616e5c2e4c7aB2b2c8BC40FAef"),
            ("USDT", "0xdAC17F958D2ee523a2206206994597C13D831ec7"),
            ("DAI", "0x6B175474E89094C44Da98b954EedeAC495271d0F"),
            ("WETH", "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2"),
        ],
        _ => {
            return Err(DefiError::UnknownKey(format!(
                "network {network} for token {symbol}"
            )))
        }
    };
    table
        .iter()
        .find(|(s, _)| *s == symbol)
        .map(|(_, addr)| addr.to_string())
        .ok_or_else(|| DefiError::UnknownKey(format!("token {symbol} on {network}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway::{AccountData, GatewayReceipt, StubGateway};

    #[test]
    fn protocol_configs_match_source() {
        let qs = quickswap();
        assert_eq!(qs.name, "QuickSwap");
        assert_eq!(qs.network, "polygon");
        assert_eq!(qs.fee_tiers, vec![30]);
        let uni = uniswap_v3();
        assert_eq!(uni.fee_tiers, vec![100, 500, 3000, 10000]);
        let aave = aave_v3_polygon();
        assert_eq!(aave.liquidation_threshold, 0.825);
        assert_eq!(aave.base_rate, 0.02);
        assert_eq!(aave.ctoken_addresses.len(), 5);
        let curve = curve_ethereum();
        assert_eq!(curve.lock_periods, vec![0, 86400, 604800, 31536000]);
        assert_eq!(curve.boost_multipliers, vec![1.0, 1.5, 2.0, 4.0]);
    }

    #[test]
    fn impermanent_loss_formula() {
        // No price change → no loss; price doubles → ≈5.72% loss.
        assert!(calculate_impermanent_loss(100.0, 100.0).abs() < 1e-9);
        let il = calculate_impermanent_loss(100.0, 200.0);
        assert!((il - 5.7195).abs() < 0.001, "il={il}");
        // Symmetric: halving gives the same loss.
        let il_half = calculate_impermanent_loss(100.0, 50.0);
        assert!((il - il_half).abs() < 1e-9);
    }

    #[test]
    fn optimal_liquidity_amounts_both_branches() {
        // Reserves 1:2. amount_a=100 → optimal_b=200 ≤ 300 available.
        let o = calculate_optimal_liquidity_amounts(100, 300, 1000, 2000, 0.01);
        assert_eq!(o.amount_a, 100);
        assert_eq!(o.amount_b, 200);
        assert_eq!(o.min_a, 99);
        assert_eq!(o.min_b, 198);
        // amount_b=150 < 200 → optimal_a = 75.
        let o2 = calculate_optimal_liquidity_amounts(100, 150, 1000, 2000, 0.01);
        assert_eq!(o2.amount_a, 75);
        assert_eq!(o2.amount_b, 150);
        assert_eq!(o2.min_a, 74);
        assert_eq!(o2.min_b, 148);
    }

    #[test]
    fn apy_estimates_match_source_tables() {
        assert_eq!(estimate_apy("QuickSwap", "anything"), 20.8);
        assert_eq!(estimate_apy("Uniswap V3", "x"), 20.8);
        assert_eq!(estimate_apy("Aave V3", "USDC"), 2.8);
        assert_eq!(estimate_apy("Compound", "BTC"), 0.8);
        assert_eq!(estimate_apy("Aave V3", "DOGE"), 2.0);
        assert_eq!(estimate_apy("Curve Finance", "x"), 45.7);
        assert_eq!(estimate_apy("Unknown", "x"), 0.0);
    }

    #[test]
    fn token_address_tables() {
        assert_eq!(
            get_token_address("USDC", "polygon").unwrap(),
            "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174"
        );
        assert_eq!(
            get_token_address("WETH", "ethereum").unwrap(),
            "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2"
        );
        assert!(get_token_address("DOGE", "polygon").is_err());
        assert!(get_token_address("USDC", "solana").is_err());
    }

    #[test]
    fn boost_multiplier_lookup() {
        let curve = curve_ethereum();
        assert_eq!(boost_multiplier_for(&curve, 0), 1.0);
        assert_eq!(boost_multiplier_for(&curve, 604800), 2.0);
        assert_eq!(boost_multiplier_for(&curve, 31536000), 4.0);
        assert_eq!(boost_multiplier_for(&curve, 12345), 1.0);
    }

    /// Scripted gateway for operation-level tests.
    struct Scripted {
        capacity: u128,
        pending: u128,
    }

    impl ChainGateway for Scripted {
        fn swap_amm(
            &self,
            _n: &str,
            _r: &str,
            _swap: AmmSwap<'_>,
        ) -> Result<GatewayReceipt, DefiError> {
            Ok(GatewayReceipt {
                transaction_hash: "0xamm".into(),
                gas_used: 150_000,
                contract_address: None,
            })
        }
        fn swap_uniswap_v3(
            &self,
            _n: &str,
            _r: &str,
            _swap: UniswapV3Swap<'_>,
        ) -> Result<GatewayReceipt, DefiError> {
            Ok(GatewayReceipt {
                transaction_hash: "0xv3".into(),
                gas_used: 160_000,
                contract_address: None,
            })
        }
        fn send_contract_call(
            &self,
            _n: &str,
            _f: &str,
            _t: &str,
            _v: u128,
            _m: &str,
            _p: Vec<Value>,
        ) -> Result<GatewayReceipt, DefiError> {
            Ok(GatewayReceipt {
                transaction_hash: "0xcall".into(),
                gas_used: 100_000,
                contract_address: None,
            })
        }
        fn call_contract(
            &self,
            _n: &str,
            _t: &str,
            _m: &str,
            _p: Vec<Value>,
        ) -> Result<Value, DefiError> {
            Err(DefiError::Unavailable("call".into()))
        }
        fn deploy_contract(
            &self,
            _n: &str,
            _b: &str,
            _p: Vec<Value>,
            _s: &str,
        ) -> Result<GatewayReceipt, DefiError> {
            Err(DefiError::Unavailable("deploy".into()))
        }
        fn pool_reserves(
            &self,
            n: &str,
            r: &str,
            a: &str,
            b: &str,
        ) -> Result<(u128, u128), DefiError> {
            StubGateway.pool_reserves(n, r, a, b)
        }
        fn estimate_gas(
            &self,
            _n: &str,
            _f: &str,
            _t: &str,
            _m: &str,
            _p: Vec<Value>,
        ) -> Result<u64, DefiError> {
            Ok(100_000)
        }
        fn account_data(&self, _n: &str, _c: &str, _u: &str) -> Result<AccountData, DefiError> {
            Ok(AccountData {
                available_borrow_capacity: self.capacity,
            })
        }
        fn supply_apy(&self, _p: &str, _a: &str) -> Result<f64, DefiError> {
            Ok(3.65)
        }
        fn borrow_apy(&self, _p: &str, _a: &str) -> Result<f64, DefiError> {
            Ok(7.3)
        }
        fn health_factor(&self, _p: &str, _u: &str) -> Result<f64, DefiError> {
            Ok(1.8)
        }
        fn farm_base_apy(&self, _p: &str) -> Result<f64, DefiError> {
            Ok(20.0)
        }
        fn pending_rewards(&self, _f: &str, _s: &str) -> Result<u128, DefiError> {
            Ok(self.pending)
        }
    }

    #[test]
    fn swap_routes_uniswap_v3_vs_amm() {
        let g = Scripted {
            capacity: 0,
            pending: 0,
        };
        let r = swap_tokens(&g, &uniswap_v3(), "WETH", "USDC", 100, 90, "0xme").unwrap();
        assert_eq!(r["transaction_hash"], "0xv3");
        let r2 = swap_tokens(&g, &quickswap(), "WMATIC", "USDC", 100, 90, "0xme").unwrap();
        assert_eq!(r2["transaction_hash"], "0xamm");
        assert_eq!(r2["path"], json!(["WMATIC", "USDC"]));
    }

    #[test]
    fn add_liquidity_uses_stub_reserves() {
        let g = Scripted {
            capacity: 0,
            pending: 0,
        };
        // Stub reserves 1e6 / 2e6 (ratio 2): amount_a 1000 → amount_b 2000.
        let r = add_liquidity(&g, &quickswap(), "A", "B", 1000, 5000, "0xme").unwrap();
        assert_eq!(r["amount_a_used"], 1000);
        assert_eq!(r["amount_b_used"], 2000);
    }

    #[test]
    fn supply_and_borrow_flow() {
        let g = Scripted {
            capacity: 500,
            pending: 0,
        };
        let aave = aave_v3_polygon();
        let s = supply_lending(&g, &aave, "USDC", 36500, "0xme").unwrap();
        assert_eq!(s["supply_apy"], 3.65);
        // 36500 × 3.65% / 365 = 3.65 exactly.
        assert_eq!(s["estimated_daily_earnings"], 3.65);
        assert!(supply_lending(&g, &aave, "DOGE", 1, "0xme").is_err());
        let b = borrow_asset(&g, &aave, "DAI", 500, "0xme").unwrap();
        assert_eq!(b["health_factor"], 1.8);
        let err = borrow_asset(&g, &aave, "DAI", 501, "0xme").unwrap_err();
        assert_eq!(
            err,
            DefiError::Rejected("Insufficient collateral for borrow amount".into())
        );
    }

    #[test]
    fn stake_and_claim_flow() {
        let g = Scripted {
            capacity: 0,
            pending: 0,
        };
        let curve = curve_ethereum();
        let s = stake_yield_farm(&g, &curve, 1000, 604800, "0xme").unwrap();
        assert_eq!(s["boost_multiplier"], 2.0);
        assert_eq!(s["apy"], 40.0);
        assert!(s["lock_end_time"].as_i64().unwrap() > 0);
        let s0 = stake_yield_farm(&g, &curve, 1000, 0, "0xme").unwrap();
        assert!(s0["lock_end_time"].is_null());
        // No pending rewards → source's no_rewards short-circuit.
        let c = claim_rewards(&g, &curve, "0xme").unwrap();
        assert_eq!(c["status"], "no_rewards");
        let g2 = Scripted {
            capacity: 0,
            pending: 42,
        };
        let c2 = claim_rewards(&g2, &curve, "0xme").unwrap();
        assert_eq!(c2["rewards_claimed"], 42);
        assert_eq!(c2["reward_token"], "CRV");
    }
}
