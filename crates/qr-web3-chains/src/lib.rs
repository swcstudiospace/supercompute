//! qr-web3-chains — Ethereum and Polygon Web3 clients.
//!
//! Rust rewrite of two Julia TOOL sources:
//! - `010_function-patterns/lib/ethereum_client.jl` (module `EthereumClient`)
//! - `010_function-patterns/lib/polygon_client.jl` (module `PolygonClient`)
//!
//! Both clients expose the sources' full surface — network presets,
//! transaction / contract-call / receipt types, deploy / send / call,
//! balance / gas / nonce queries, and the DeFi helpers (Uniswap V3 swap and
//! Chainlink price on Ethereum; QuickSwap-style swap, Chainlink oracle and
//! gas optimisation on Polygon).
//!
//! HTTP is behind the [`rpc::RpcTransport`] trait (see that module for why,
//! and for the documented stub transport). No live RPC is attempted by this
//! crate's tests; they run against scripted transports.

pub mod abi;
pub mod ethereum;
pub mod polygon;
pub mod rpc;
pub mod sha256;

pub use abi::{AbiMethod, AbiValue, DecodedValue, Wei};
pub use ethereum::{
    ethereum_goerli, ethereum_mainnet, ethereum_sepolia, EthContractCall, EthTransaction,
    EthTransactionReceipt, EthereumClient, EthereumNetwork, GasPrices,
};
pub use polygon::{
    polygon_mainnet, polygon_testnet, GasPriority, PolygonClient, PolygonContractCall,
    PolygonNetwork, PolygonTransaction, PolygonTransactionReceipt,
};
pub use rpc::{RpcError, RpcTransport, UnavailableTransport};
