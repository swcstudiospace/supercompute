//! qr-defi — DeFi protocol integration and NFT management.
//!
//! Rust rewrite of two Julia TOOL sources:
//! - `010_function-patterns/lib/defi_protocols.jl` (module `DeFiProtocols`)
//! - `010_function-patterns/lib/nft_manager.jl` (module `NFTManager`)
//!
//! Both sources drive the Polygon/Ethereum clients from `qr-web3-chains`
//! directly (HTTP contract calls, gas queries, transaction submission).
//! In this port that whole chain/analytics surface sits behind the
//! [`gateway::ChainGateway`] trait; [`gateway::UnavailableGateway`] is the
//! documented stub implementation (every operation fails with
//! [`DefiError::Unavailable`]) and tests use scripted gateways. All pure
//! logic — impermanent loss, optimal liquidity amounts, APY estimates,
//! token/currency address tables, rarity scoring, marketplace fees — is
//! ported faithfully and tested.
//!
//! Source notes:
//! - Julia `BigInt` amounts are `u128` here.
//! - Julia `DateTime` values are epoch seconds (`i64`).
//! - The Julia source exports `remove_liquidity`, `repay_loan`,
//!   `unstake_yield_farm` and `get_pool_info` (DeFi) and `transfer_nft`,
//!   `burn_nft`, `set_collection_metadata`, `update_royalties`,
//!   `cancel_listing`, `make_offer`, `accept_offer` and
//!   `update_nft_metadata` (NFT) but never defines them; they are not
//!   ported, because there is no source logic to port.
//! - Several helpers the defined functions call (`get_supply_apy`,
//!   `get_borrow_apy`, `get_farm_base_apy`, `get_pending_rewards`,
//!   `get_account_data`, `calculate_health_factor`, the two swap
//!   executors) are likewise undefined in the source; they are the
//!   `ChainGateway` trait surface. `calculate_daily_earnings`,
//!   `calculate_daily_interest`, `calculate_daily_rewards` and
//!   `calculate_pool_share` are also undefined in the source; the port
//!   implements them with the standard definitions (amount × APY% / 365;
//!   deposited share of post-deposit reserves) and says so at each site.

pub mod defi_protocols;
pub mod gateway;
pub mod nft_manager;

pub use defi_protocols::{
    aave_v3_polygon, calculate_impermanent_loss, curve_ethereum, estimate_apy, quickswap,
    sushiswap_ethereum, sushiswap_polygon, uniswap_v3, Dex, LendingPosition, LendingProtocol,
    LiquidityPool, ProtocolConfig, YieldFarm, YieldFarmPosition,
};
pub use gateway::{
    AmmSwap, ChainGateway, ContractCall, DefiError, GatewayReceipt, StubGateway,
    UnavailableGateway, UniswapV3Swap,
};
pub use nft_manager::{
    looksrare_ethereum, magic_eden_polygon, opensea_ethereum, opensea_polygon, NftCollection,
    NftMarketplace, NftMetadata, NftPosition,
};
