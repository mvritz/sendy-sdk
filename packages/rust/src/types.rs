use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Timeframe {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackedWallet {
    pub id: serde_json::Value,
    pub wallet_address: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletsResponse {
    pub associated_wallets: Vec<String>,
    pub tracked_wallets: Vec<TrackedWallet>,
    pub all_addresses: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WalletAddressBody<'a> {
    pub wallet_address: &'a str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BalanceHistoryBody<'a> {
    pub wallet_address: &'a str,
    pub timeframe: Timeframe,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TokenPnlBody<'a> {
    pub wallet_address: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<&'a str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActivityBody<'a> {
    pub wallet_address: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MintTradesBody<'a> {
    pub wallet_address: &'a str,
    pub address: &'a str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletTradeStreamReady {
    pub wallet_address: String,
    pub filter: String,
    pub token_mint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletTradeEvent {
    pub wallet: String,
    pub ticker: Option<String>,
    pub time: Option<serde_json::Value>,
    pub token_address: String,
    pub side: Option<String>,
    pub market_cap: Option<f64>,
    pub at_market_cap: Option<f64>,
    pub price: Option<f64>,
    pub sol_amount: Option<f64>,
    pub pnl_sol: Option<f64>,
    pub pnl_usd: Option<f64>,
    pub tx_hash: Option<String>,
    pub tx_sub_type: Option<String>,
}
