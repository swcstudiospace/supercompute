//! Port of `010_function-patterns/lib/nft_manager.jl`
//! (module `NFTManager`).
//!
//! Collection deployment, minting, marketplace listing/buying, metadata
//! and analytics. Chain execution goes through
//! [`crate::gateway::ChainGateway`]. Two of the source's helpers are
//! mocks *in the source itself* and are ported as the source defines
//! them, labelled as such: `upload_json_to_pinata` (derives a fake IPFS
//! URI from the content hash) and `fetch_metadata_from_uri` /
//! `get_collection_stats` / `calculate_trait_rarity` (fixed sample
//! data). They sit behind the [`IpfsUploader`] / [`MetadataFetcher`]
//! traits so a real backend can replace them.

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::gateway::{explorer_url, now_epoch_secs, ChainGateway, ContractCall, DefiError};

/// Julia `NFTMetadata`. Attributes are raw JSON objects (Julia:
/// `Vector{Dict{String,Any}}`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NftMetadata {
    pub name: String,
    pub description: String,
    pub image: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation_url: Option<String>,
    pub attributes: Vec<Map<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub youtube_url: Option<String>,
}

impl NftMetadata {
    /// The JSON dictionary the source builds in `upload_to_ipfs`
    /// (optional fields present only when set).
    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Parse from a fetched metadata JSON object (Julia:
    /// `get_nft_metadata`'s field-by-field `get(..., default)` reads).
    pub fn from_json(v: &Value) -> Self {
        let get_str = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|s| s.to_string());
        let attributes = v
            .get("attributes")
            .and_then(|a| a.as_array())
            .map(|arr| arr.iter().filter_map(|a| a.as_object().cloned()).collect())
            .unwrap_or_default();
        NftMetadata {
            name: get_str("name").unwrap_or_default(),
            description: get_str("description").unwrap_or_default(),
            image: get_str("image").unwrap_or_default(),
            external_url: get_str("external_url"),
            animation_url: get_str("animation_url"),
            attributes,
            background_color: get_str("background_color"),
            youtube_url: get_str("youtube_url"),
        }
    }
}

/// Julia `NFTCollection`.
#[derive(Debug, Clone, PartialEq)]
pub struct NftCollection {
    pub contract_address: String,
    pub name: String,
    pub symbol: String,
    pub network: String,
    pub owner: String,
    pub total_supply: u64,
    pub max_supply: Option<u64>,
    pub base_uri: String,
    pub royalty_recipient: String,
    pub royalty_percentage: f64,
    pub is_revealed: bool,
}

/// Julia `NFTMarketplace`.
#[derive(Debug, Clone, PartialEq)]
pub struct NftMarketplace {
    pub name: String,
    pub contract_address: String,
    pub network: String,
    pub fee_percentage: f64,
    pub supported_currencies: Vec<String>,
    pub supports_auctions: bool,
    pub supports_offers: bool,
}

/// Julia `NFTPosition`.
#[derive(Debug, Clone, PartialEq)]
pub struct NftPosition {
    pub collection_address: String,
    pub token_id: u64,
    pub owner: String,
    pub metadata: NftMetadata,
    pub listing_price: Option<u128>,
    pub marketplace: Option<String>,
    pub last_sale_price: Option<u128>,
    pub rarity_rank: Option<u64>,
}

// ============================================================================
// Marketplace configurations (the source's consts, verbatim values)
// ============================================================================

/// Julia `OPENSEA_POLYGON`.
pub fn opensea_polygon() -> NftMarketplace {
    NftMarketplace {
        name: "OpenSea".into(),
        contract_address: "0x00000000000000ADc04C56Bf30aC9d3c0aAF14dC".into(),
        network: "polygon".into(),
        fee_percentage: 2.5,
        supported_currencies: vec!["ETH".into(), "WETH".into(), "USDC".into(), "DAI".into()],
        supports_auctions: true,
        supports_offers: true,
    }
}

/// Julia `OPENSEA_ETHEREUM`.
pub fn opensea_ethereum() -> NftMarketplace {
    NftMarketplace {
        network: "ethereum".into(),
        ..opensea_polygon()
    }
}

/// Julia `MAGIC_EDEN_POLYGON`.
pub fn magic_eden_polygon() -> NftMarketplace {
    NftMarketplace {
        name: "Magic Eden".into(),
        contract_address: "0x3c6401f0D2b0b1f5687a5C5e0C4094f5C4B8ad5B".into(),
        network: "polygon".into(),
        fee_percentage: 2.0,
        supported_currencies: vec!["MATIC".into(), "ETH".into(), "USDC".into()],
        supports_auctions: true,
        supports_offers: true,
    }
}

/// Julia `LOOKSRARE_ETHEREUM`.
pub fn looksrare_ethereum() -> NftMarketplace {
    NftMarketplace {
        name: "LooksRare".into(),
        contract_address: "0x59728544B08AB483533076417FbBB2fD0B17CE3a".into(),
        network: "ethereum".into(),
        fee_percentage: 2.0,
        supported_currencies: vec!["ETH".into(), "WETH".into()],
        supports_auctions: true,
        supports_offers: true,
    }
}

// ============================================================================
// IPFS / metadata fetching — trait surfaces with the source's own mocks
// ============================================================================

/// IPFS upload backend (Julia: `upload_json_to_pinata`).
pub trait IpfsUploader {
    fn upload_json(&self, json_data: &Value) -> Result<String, DefiError>;
}

/// The source's own mock Pinata upload: SHA-256 of the JSON, formatted
/// as `ipfs://Qm<first 46 hex chars>`. Ported exactly as the source
/// defines it — it is a placeholder in the source, not a real upload.
#[derive(Debug, Default, Clone, Copy)]
pub struct MockPinataUploader;

impl IpfsUploader for MockPinataUploader {
    fn upload_json(&self, json_data: &Value) -> Result<String, DefiError> {
        let content_hash = qr_web3_chains::sha256::sha256_hex(&json_data.to_string());
        Ok(format!("ipfs://Qm{}", &content_hash[..46]))
    }
}

/// Metadata fetch backend (Julia: `fetch_metadata_from_uri`).
pub trait MetadataFetcher {
    fn fetch_metadata(&self, uri: &str) -> Result<Value, DefiError>;
}

/// The source's own mock fetcher: returns its fixed sample metadata
/// regardless of URI, exactly as the source defines it.
#[derive(Debug, Default, Clone, Copy)]
pub struct MockMetadataFetcher;

impl MetadataFetcher for MockMetadataFetcher {
    fn fetch_metadata(&self, _uri: &str) -> Result<Value, DefiError> {
        Ok(json!({
            "name": "Sample NFT",
            "description": "A sample NFT",
            "image": "ipfs://QmSampleImageHash",
            "attributes": [
                {"trait_type": "Color", "value": "Blue"},
                {"trait_type": "Rarity", "value": "Common"}
            ]
        }))
    }
}

// ============================================================================
// Collection functions
// ============================================================================

/// Julia `get_erc721_bytecode` — the source's own simplified placeholder
/// bytecode, verbatim.
pub fn get_erc721_bytecode() -> &'static str {
    "608060405234801561001057600080fd5b506040516200..."
}

/// Julia `create_collection` — deploy an ERC-721 collection; defaults
/// are the source's: royalty recipient = owner, 5% royalties, not
/// revealed, zero initial supply.
pub fn create_collection(
    gateway: &dyn ChainGateway,
    network_name: &str,
    name: &str,
    symbol: &str,
    max_supply: u64,
    base_uri: &str,
    owner: &str,
) -> Result<Value, DefiError> {
    let receipt = gateway.deploy_contract(
        network_name,
        get_erc721_bytecode(),
        vec![
            json!(name),
            json!(symbol),
            json!(base_uri),
            json!(max_supply),
            json!(owner),
        ],
        owner,
    )?;
    let contract_address = receipt.contract_address.clone().unwrap_or_default();
    let collection = NftCollection {
        contract_address: contract_address.clone(),
        name: name.to_string(),
        symbol: symbol.to_string(),
        network: network_name.to_string(),
        owner: owner.to_string(),
        total_supply: 0,
        max_supply: Some(max_supply),
        base_uri: base_uri.to_string(),
        royalty_recipient: owner.to_string(),
        royalty_percentage: 5.0,
        is_revealed: false,
    };
    Ok(json!({
        "collection": {
            "contract_address": collection.contract_address,
            "name": collection.name,
            "symbol": collection.symbol,
            "network": collection.network,
            "owner": collection.owner,
            "total_supply": collection.total_supply,
            "max_supply": collection.max_supply,
            "base_uri": collection.base_uri,
            "royalty_recipient": collection.royalty_recipient,
            "royalty_percentage": collection.royalty_percentage,
            "is_revealed": collection.is_revealed,
        },
        "transaction_hash": receipt.transaction_hash,
        "contract_address": contract_address,
        "deployment_cost": receipt.gas_used,
        "explorer_url": format!("{}/address/{}", explorer_url(network_name), contract_address),
    }))
}

/// Julia `mint_nft` — mint a single NFT.
pub fn mint_nft(
    gateway: &dyn ChainGateway,
    collection: &NftCollection,
    to: &str,
    token_id: u64,
    metadata_uri: &str,
    minter: &str,
) -> Result<Value, DefiError> {
    let receipt = gateway.send_contract_call(
        &collection.network,
        minter,
        &collection.contract_address,
        0,
        "mint",
        vec![json!(to), json!(token_id), json!(metadata_uri)],
    )?;
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "token_id": token_id,
        "owner": to,
        "metadata_uri": metadata_uri,
        "collection_address": collection.contract_address,
        "explorer_url": format!("{}/tx/{}", explorer_url(&collection.network), receipt.transaction_hash),
    }))
}

/// Julia `batch_mint_nft` — batch mint; the three vectors must have the
/// same length (the source's `error(...)` otherwise). The transaction
/// gas limit is the source's estimate × 1.5.
pub fn batch_mint_nft(
    gateway: &dyn ChainGateway,
    collection: &NftCollection,
    recipients: &[String],
    token_ids: &[u64],
    metadata_uris: &[String],
    minter: &str,
) -> Result<Value, DefiError> {
    if recipients.len() != token_ids.len() || recipients.len() != metadata_uris.len() {
        return Err(DefiError::Rejected(
            "Recipients, token_ids, and metadata_uris must have same length".into(),
        ));
    }
    let params = vec![json!(recipients), json!(token_ids), json!(metadata_uris)];
    let base_gas = gateway.estimate_gas(
        &collection.network,
        minter,
        &collection.contract_address,
        "batchMint",
        params.clone(),
    )?;
    let gas_limit = (base_gas as f64 * 1.5) as u64;
    let receipt = gateway.send_contract_call_with_gas(
        &collection.network,
        ContractCall {
            from: minter,
            to: &collection.contract_address,
            value: 0,
            method: "batchMint",
            params,
        },
        Some(gas_limit),
    )?;
    // Gas savings vs individual mints, per the source's estimate of
    // 100,000 gas per individual mint.
    let individual_gas_cost = 100_000i64 * recipients.len() as i64;
    let gas_savings = individual_gas_cost - receipt.gas_used as i64;
    let savings_percentage = gas_savings as f64 / individual_gas_cost as f64 * 100.0;
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "minted_count": recipients.len(),
        "token_ids": token_ids,
        "recipients": recipients,
        "gas_used": receipt.gas_used,
        "gas_savings": gas_savings,
        "savings_percentage": savings_percentage,
        "explorer_url": format!("{}/tx/{}", explorer_url(&collection.network), receipt.transaction_hash),
    }))
}

// ============================================================================
// Marketplace functions
// ============================================================================

/// The marketplace fee on a price (Julia: `floor(price × fee% / 100)`).
pub fn marketplace_fee(marketplace: &NftMarketplace, price: u128) -> u128 {
    (price as f64 * marketplace.fee_percentage / 100.0).floor() as u128
}

/// Julia `list_nft_for_sale` — list on a marketplace; unsupported
/// currencies error with the source's message.
#[allow(clippy::too_many_arguments)]
pub fn list_nft_for_sale(
    gateway: &dyn ChainGateway,
    marketplace: &NftMarketplace,
    collection_address: &str,
    token_id: u64,
    price: u128,
    currency: &str,
    duration: i64,
    seller: &str,
) -> Result<Value, DefiError> {
    if !marketplace
        .supported_currencies
        .iter()
        .any(|c| c == currency)
    {
        return Err(DefiError::Rejected(format!(
            "Currency {currency} not supported by {}",
            marketplace.name
        )));
    }
    let fee = marketplace_fee(marketplace, price);
    let end_time = now_epoch_secs() + duration;
    let currency_address = get_currency_address(currency, &marketplace.network)?;
    let order_params = vec![
        json!(collection_address),
        json!(token_id),
        json!(1),
        json!(seller),
        json!(currency_address),
        json!(marketplace.contract_address),
        json!(price),
        json!(price),
        json!(0),
        json!(end_time),
        json!(0),
        json!("0x0000000000000000000000000000000000000000000000000000000000000000"),
        json!(0),
        json!("0x0000000000000000000000000000000000000000000000000000000000000000"),
        json!(fee),
        json!(0),
        json!(0),
    ];
    let receipt = gateway.send_contract_call(
        &marketplace.network,
        seller,
        &marketplace.contract_address,
        0,
        "fulfillBasicOrder",
        vec![Value::Array(order_params)],
    )?;
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "marketplace": marketplace.name,
        "collection_address": collection_address,
        "token_id": token_id,
        "listing_price": price,
        "currency": currency,
        "marketplace_fee": fee,
        "duration_seconds": duration,
        "end_time": end_time,
        "explorer_url": format!("{}/tx/{}", explorer_url(&marketplace.network), receipt.transaction_hash),
    }))
}

/// Julia `buy_nft` — buy a listed NFT; the transaction carries the
/// total cost as value when paying in the native token (ETH / MATIC).
pub fn buy_nft(
    gateway: &dyn ChainGateway,
    marketplace: &NftMarketplace,
    collection_address: &str,
    token_id: u64,
    price: u128,
    currency: &str,
    buyer: &str,
) -> Result<Value, DefiError> {
    let fee = marketplace_fee(marketplace, price);
    let total_cost = price + fee;
    let currency_address = get_currency_address(currency, &marketplace.network)?;
    let value = if currency == "ETH" || currency == "MATIC" {
        total_cost
    } else {
        0
    };
    let receipt = gateway.send_contract_call(
        &marketplace.network,
        buyer,
        &marketplace.contract_address,
        value,
        "buyItem",
        vec![
            json!(collection_address),
            json!(token_id),
            json!(currency_address),
            json!(price),
        ],
    )?;
    Ok(json!({
        "transaction_hash": receipt.transaction_hash,
        "marketplace": marketplace.name,
        "collection_address": collection_address,
        "token_id": token_id,
        "purchase_price": price,
        "marketplace_fee": fee,
        "total_cost": total_cost,
        "currency": currency,
        "buyer": buyer,
        "explorer_url": format!("{}/tx/{}", explorer_url(&marketplace.network), receipt.transaction_hash),
    }))
}

// ============================================================================
// Metadata functions
// ============================================================================

/// Julia `upload_to_ipfs` — serialise the metadata and upload it,
/// returning the URI.
pub fn upload_to_ipfs(
    uploader: &dyn IpfsUploader,
    metadata: &NftMetadata,
) -> Result<String, DefiError> {
    uploader.upload_json(&metadata.to_json())
}

/// Julia `get_nft_metadata` — read the token URI on-chain, then fetch
/// and parse the metadata document.
pub fn get_nft_metadata(
    gateway: &dyn ChainGateway,
    fetcher: &dyn MetadataFetcher,
    collection_address: &str,
    token_id: u64,
    network: &str,
) -> Result<NftMetadata, DefiError> {
    let uri_value = gateway.call_contract(
        network,
        collection_address,
        "tokenURI",
        vec![json!(token_id)],
    )?;
    let uri = uri_value.as_str().unwrap_or_default().to_string();
    let metadata_json = fetcher.fetch_metadata(&uri)?;
    Ok(NftMetadata::from_json(&metadata_json))
}

// ============================================================================
// Analytics functions
// ============================================================================

/// Julia `get_collection_stats` — the source's own mock statistics
/// (its comment: "would be replaced with real API calls"), ported as
/// defined. Amounts are wei-denominated; the three values that exceed
/// `u64` (the source's `BigInt`s) are carried as decimal strings so
/// their exact values survive JSON's integer range.
pub fn get_collection_stats(_collection_address: &str, _network: &str) -> Value {
    json!({
        "floor_price": 1500000000000000000u64,
        "total_volume": "45000000000000000000",
        "total_supply": 10000,
        "unique_owners": 3421,
        "average_price": 2300000000000000000u64,
        "sales_24h": 23,
        "volume_24h": "34500000000000000000",
        "price_change_24h": -5.2,
        "market_cap": "15000000000000000000000",
        "last_updated": now_epoch_secs(),
    })
}

/// Julia `calculate_trait_rarity` — the source's mock returns 100.0
/// for every trait; ported as defined.
pub fn calculate_trait_rarity(
    _trait_type: &str,
    _trait_value: &str,
    _collection_stats: &Value,
) -> f64 {
    100.0
}

/// Julia `calculate_rarity_score` — mean trait rarity over the
/// metadata's attributes; 0.0 when there are none.
pub fn calculate_rarity_score(metadata: &NftMetadata, collection_stats: &Value) -> f64 {
    if metadata.attributes.is_empty() {
        return 0.0;
    }
    let mut total = 0.0;
    for attribute in &metadata.attributes {
        let trait_type = attribute
            .get("trait_type")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let trait_value = match attribute.get("value") {
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
            None => String::new(),
        };
        total += calculate_trait_rarity(trait_type, &trait_value, collection_stats);
    }
    total / metadata.attributes.len() as f64
}

/// Julia `get_currency_address` — the source's currency tables.
pub fn get_currency_address(symbol: &str, network: &str) -> Result<String, DefiError> {
    let table: &[(&str, &str)] = match network {
        "polygon" => &[
            ("MATIC", "0x0000000000000000000000000000000000001010"),
            ("ETH", "0x7ceB23fD6bC0adD59E62ac25578270cFf1b9f619"),
            ("USDC", "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174"),
            ("DAI", "0x8f3Cf7ad23Cd3CaDbD9735AFf958023239c6A063"),
        ],
        "ethereum" => &[
            ("ETH", "0x0000000000000000000000000000000000000000"),
            ("WETH", "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2"),
            ("USDC", "0xA0b86a33E6441E616e5c2e4c7aB2b2c8BC40FAef"),
            ("DAI", "0x6B175474E89094C44Da98b954EedeAC495271d0F"),
        ],
        _ => {
            return Err(DefiError::UnknownKey(format!(
                "network {network} for currency {symbol}"
            )))
        }
    };
    table
        .iter()
        .find(|(s, _)| *s == symbol)
        .map(|(_, addr)| addr.to_string())
        .ok_or_else(|| DefiError::UnknownKey(format!("currency {symbol} on {network}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway::{AccountData, AmmSwap, GatewayReceipt, UniswapV3Swap};

    fn sample_metadata() -> NftMetadata {
        let mut attr = Map::new();
        attr.insert("trait_type".into(), json!("Color"));
        attr.insert("value".into(), json!("Blue"));
        NftMetadata {
            name: "Test".into(),
            description: "A test NFT".into(),
            image: "ipfs://img".into(),
            external_url: None,
            animation_url: None,
            attributes: vec![attr],
            background_color: None,
            youtube_url: None,
        }
    }

    #[test]
    fn marketplace_configs_match_source() {
        let os = opensea_polygon();
        assert_eq!(os.fee_percentage, 2.5);
        assert_eq!(os.supported_currencies.len(), 4);
        let me = magic_eden_polygon();
        assert_eq!(me.fee_percentage, 2.0);
        assert_eq!(me.network, "polygon");
        let lr = looksrare_ethereum();
        assert_eq!(lr.supported_currencies, vec!["ETH", "WETH"]);
    }

    #[test]
    fn metadata_json_omits_unset_optionals() {
        let v = sample_metadata().to_json();
        assert_eq!(v["name"], "Test");
        assert!(v.get("external_url").is_none());
        assert_eq!(v["attributes"][0]["trait_type"], "Color");
        let parsed = NftMetadata::from_json(&v);
        assert_eq!(parsed.name, "Test");
        assert_eq!(parsed.attributes.len(), 1);
    }

    #[test]
    fn mock_ipfs_upload_matches_source_shape() {
        let uri = upload_to_ipfs(&MockPinataUploader, &sample_metadata()).unwrap();
        assert!(uri.starts_with("ipfs://Qm"), "uri={uri}");
        assert_eq!(uri.len(), "ipfs://Qm".len() + 46);
    }

    #[test]
    fn mock_metadata_fetch_and_rarity() {
        let fetcher = MockMetadataFetcher;
        let md = NftMetadata::from_json(&fetcher.fetch_metadata("ipfs://any").unwrap());
        assert_eq!(md.name, "Sample NFT");
        assert_eq!(md.attributes.len(), 2);
        let stats = get_collection_stats("0xabc", "polygon");
        assert_eq!(stats["total_supply"], 10000);
        assert_eq!(stats["price_change_24h"], -5.2);
        // Source mock trait rarity is 100.0 → mean is 100.0.
        assert_eq!(calculate_rarity_score(&md, &stats), 100.0);
        let empty = NftMetadata {
            attributes: vec![],
            ..sample_metadata()
        };
        assert_eq!(calculate_rarity_score(&empty, &stats), 0.0);
    }

    #[test]
    fn currency_address_tables() {
        assert_eq!(
            get_currency_address("MATIC", "polygon").unwrap(),
            "0x0000000000000000000000000000000000001010"
        );
        assert_eq!(
            get_currency_address("ETH", "ethereum").unwrap(),
            "0x0000000000000000000000000000000000000000"
        );
        assert!(get_currency_address("SOL", "polygon").is_err());
    }

    struct NftGateway {
        gas_used: u64,
    }

    impl ChainGateway for NftGateway {
        fn swap_amm(
            &self,
            _n: &str,
            _r: &str,
            _swap: AmmSwap<'_>,
        ) -> Result<GatewayReceipt, DefiError> {
            Err(DefiError::Unavailable("swap".into()))
        }
        fn swap_uniswap_v3(
            &self,
            _n: &str,
            _r: &str,
            _swap: UniswapV3Swap<'_>,
        ) -> Result<GatewayReceipt, DefiError> {
            Err(DefiError::Unavailable("swap".into()))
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
            let call = ContractCall {
                from: f,
                to: t,
                value: v,
                method: m,
                params: p,
            };
            self.send_contract_call_with_gas(n, call, None)
        }
        fn send_contract_call_with_gas(
            &self,
            _n: &str,
            _call: ContractCall<'_>,
            _g: Option<u64>,
        ) -> Result<GatewayReceipt, DefiError> {
            Ok(GatewayReceipt {
                transaction_hash: "0xnft".into(),
                gas_used: self.gas_used,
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
            Ok(json!("ipfs://token-uri"))
        }
        fn deploy_contract(
            &self,
            _n: &str,
            _b: &str,
            _p: Vec<Value>,
            _s: &str,
        ) -> Result<GatewayReceipt, DefiError> {
            Ok(GatewayReceipt {
                transaction_hash: "0xdeploy".into(),
                gas_used: 900_000,
                contract_address: Some("0xcollection".into()),
            })
        }
        fn pool_reserves(
            &self,
            _n: &str,
            _r: &str,
            _a: &str,
            _b: &str,
        ) -> Result<(u128, u128), DefiError> {
            Err(DefiError::Unavailable("reserves".into()))
        }
        fn estimate_gas(
            &self,
            _n: &str,
            _f: &str,
            _t: &str,
            _m: &str,
            _p: Vec<Value>,
        ) -> Result<u64, DefiError> {
            Ok(80_000)
        }
        fn account_data(&self, _n: &str, _c: &str, _u: &str) -> Result<AccountData, DefiError> {
            Err(DefiError::Unavailable("account".into()))
        }
        fn supply_apy(&self, _p: &str, _a: &str) -> Result<f64, DefiError> {
            Err(DefiError::Unavailable("apy".into()))
        }
        fn borrow_apy(&self, _p: &str, _a: &str) -> Result<f64, DefiError> {
            Err(DefiError::Unavailable("apy".into()))
        }
        fn health_factor(&self, _p: &str, _u: &str) -> Result<f64, DefiError> {
            Err(DefiError::Unavailable("hf".into()))
        }
        fn farm_base_apy(&self, _p: &str) -> Result<f64, DefiError> {
            Err(DefiError::Unavailable("apy".into()))
        }
        fn pending_rewards(&self, _f: &str, _s: &str) -> Result<u128, DefiError> {
            Err(DefiError::Unavailable("pending".into()))
        }
    }

    fn collection() -> NftCollection {
        NftCollection {
            contract_address: "0xcollection".into(),
            name: "C".into(),
            symbol: "C".into(),
            network: "polygon".into(),
            owner: "0xowner".into(),
            total_supply: 0,
            max_supply: Some(100),
            base_uri: "ipfs://base/".into(),
            royalty_recipient: "0xowner".into(),
            royalty_percentage: 5.0,
            is_revealed: false,
        }
    }

    #[test]
    fn create_collection_and_mint() {
        let g = NftGateway { gas_used: 50_000 };
        let r = create_collection(
            &g,
            "polygon",
            "Cool",
            "COOL",
            100,
            "ipfs://base/",
            "0xowner",
        )
        .unwrap();
        assert_eq!(r["contract_address"], "0xcollection");
        assert_eq!(r["deployment_cost"], 900_000);
        assert_eq!(
            r["explorer_url"],
            "https://polygonscan.com/address/0xcollection"
        );
        let m = mint_nft(&g, &collection(), "0xto", 7, "ipfs://m/7", "0xminter").unwrap();
        assert_eq!(m["token_id"], 7);
        assert_eq!(m["owner"], "0xto");
    }

    #[test]
    fn batch_mint_validates_lengths_and_reports_savings() {
        let g = NftGateway { gas_used: 150_000 };
        let err = batch_mint_nft(
            &g,
            &collection(),
            &["a".into()],
            &[1, 2],
            &["u".into()],
            "0xm",
        )
        .unwrap_err();
        assert!(matches!(err, DefiError::Rejected(_)));
        let r = batch_mint_nft(
            &g,
            &collection(),
            &["a".into(), "b".into()],
            &[1, 2],
            &["u1".into(), "u2".into()],
            "0xm",
        )
        .unwrap();
        assert_eq!(r["minted_count"], 2);
        // Individual estimate 200,000 − 150,000 used = 50,000 saved = 25%.
        assert_eq!(r["gas_savings"], 50_000);
        assert_eq!(r["savings_percentage"], 25.0);
    }

    #[test]
    fn list_and_buy_with_fees() {
        let g = NftGateway { gas_used: 60_000 };
        let mp = opensea_polygon();
        assert_eq!(marketplace_fee(&mp, 1000), 25);
        let l = list_nft_for_sale(&g, &mp, "0xc", 3, 1000, "USDC", 3600, "0xseller").unwrap();
        assert_eq!(l["marketplace_fee"], 25);
        assert_eq!(l["listing_price"], 1000);
        let err = list_nft_for_sale(&g, &mp, "0xc", 3, 1000, "SOL", 3600, "0xs").unwrap_err();
        assert_eq!(
            err,
            DefiError::Rejected("Currency SOL not supported by OpenSea".into())
        );
        let b = buy_nft(&g, &mp, "0xc", 3, 1000, "USDC", "0xbuyer").unwrap();
        assert_eq!(b["total_cost"], 1025);
    }

    #[test]
    fn get_metadata_via_gateway_and_mock_fetcher() {
        let g = NftGateway { gas_used: 0 };
        let md = get_nft_metadata(&g, &MockMetadataFetcher, "0xc", 1, "polygon").unwrap();
        assert_eq!(md.name, "Sample NFT");
    }
}
