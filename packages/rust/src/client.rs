use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use url::Url;

use crate::error::SendyError;
use crate::types::{
    ActivityBody, BalanceHistoryBody, MintTradesBody, Timeframe, TokenPnlBody, WalletAddressBody,
    WalletsResponse,
};

pub const DEFAULT_SENDY_API_V2_URL: &str = "https://api.sendy.lol/api/v2";
pub const DEFAULT_SENDY_WS_ORIGIN: &str = "https://api.sendy.lol";
pub const DEFAULT_SOCKET_IO_PATH: &str = "/socket.io";

#[derive(Debug, Clone)]
pub struct SendyClient {
    api_key: String,
    base_url: Url,
    http: reqwest::Client,
    #[cfg(feature = "streaming")]
    ws_origin: String,
    #[cfg(feature = "streaming")]
    socket_io_path: String,
}

impl SendyClient {
    pub fn new(api_key: impl Into<String>) -> Result<Self, SendyError> {
        Self::builder(api_key).build()
    }

    pub fn builder(api_key: impl Into<String>) -> SendyClientBuilder {
        SendyClientBuilder::new(api_key)
    }

    pub async fn wallets(&self) -> Result<WalletsResponse, SendyError> {
        self.get("/sdk/wallets").await
    }

    pub async fn wallet_balance_history(
        &self,
        wallet_address: &str,
        timeframe: Timeframe,
    ) -> Result<Value, SendyError> {
        self.post(
            "/sdk/wallet/balance-history",
            &BalanceHistoryBody {
                wallet_address,
                timeframe,
            },
        )
        .await
    }

    pub async fn wallet_positions(&self, wallet_address: &str) -> Result<Value, SendyError> {
        self.post(
            "/sdk/wallet/positions",
            &WalletAddressBody { wallet_address },
        )
        .await
    }

    pub async fn wallet_token_pnl(
        &self,
        wallet_address: &str,
        mint: Option<&str>,
    ) -> Result<Value, SendyError> {
        self.post(
            "/sdk/wallet/token-pnl",
            &TokenPnlBody {
                wallet_address,
                mint,
            },
        )
        .await
    }

    pub async fn wallet_activity(
        &self,
        wallet_address: &str,
        limit: Option<u32>,
    ) -> Result<Value, SendyError> {
        self.post(
            "/sdk/wallet/activity",
            &ActivityBody {
                wallet_address,
                limit,
            },
        )
        .await
    }

    pub async fn wallet_mint_trades(
        &self,
        address: &str,
        wallet_address: &str,
    ) -> Result<Value, SendyError> {
        self.post(
            "/sdk/wallet/mint-trades",
            &MintTradesBody {
                wallet_address,
                address,
            },
        )
        .await
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, SendyError> {
        let response = self
            .http
            .get(self.url(path)?)
            .headers(self.headers()?)
            .send()
            .await?;
        decode(response).await
    }

    async fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, SendyError> {
        let response = self
            .http
            .post(self.url(path)?)
            .headers(self.headers()?)
            .header(CONTENT_TYPE, "application/json")
            .json(body)
            .send()
            .await?;
        decode(response).await
    }

    fn url(&self, path: &str) -> Result<Url, SendyError> {
        Ok(self.base_url.join(path.trim_start_matches('/'))?)
    }

    fn headers(&self) -> Result<HeaderMap, SendyError> {
        let mut headers = HeaderMap::new();
        let value = HeaderValue::from_str(&self.api_key)?;
        headers.insert("X-API-Key", value);
        Ok(headers)
    }

    #[cfg(feature = "streaming")]
    pub async fn connect_wallet_trade_stream(
        &self,
        wallet_address: &str,
    ) -> Result<rust_socketio::asynchronous::Client, SendyError> {
        self.connect_wallet_stream(wallet_address, None).await
    }

    #[cfg(feature = "streaming")]
    pub async fn connect_wallet_trades_for_token(
        &self,
        wallet_address: &str,
        token_mint: &str,
    ) -> Result<rust_socketio::asynchronous::Client, SendyError> {
        self.connect_wallet_stream(wallet_address, Some(token_mint)).await
    }

    #[cfg(feature = "streaming")]
    async fn connect_wallet_stream(
        &self,
        wallet_address: &str,
        token_mint: Option<&str>,
    ) -> Result<rust_socketio::asynchronous::Client, SendyError> {
        use rust_socketio::asynchronous::ClientBuilder;
        use serde_json::json;

        let mut auth = json!({
            "apiKey": self.api_key,
            "walletAddress": wallet_address,
        });
        if let Some(token_mint) = token_mint {
            auth["tokenMint"] = json!(token_mint);
        }

        let ws_url = socket_io_url(&self.ws_origin, &self.socket_io_path);

        Ok(ClientBuilder::new(ws_url)
            .namespace("/sdk/wallet")
            .auth(auth)
            .connect()
            .await?)
    }
}

#[derive(Debug, Clone)]
pub struct SendyClientBuilder {
    api_key: String,
    base_url: String,
    http: Option<reqwest::Client>,
    #[cfg(feature = "streaming")]
    ws_origin: String,
    #[cfg(feature = "streaming")]
    socket_io_path: String,
}

impl SendyClientBuilder {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: DEFAULT_SENDY_API_V2_URL.to_owned(),
            http: None,
            #[cfg(feature = "streaming")]
            ws_origin: DEFAULT_SENDY_WS_ORIGIN.to_owned(),
            #[cfg(feature = "streaming")]
            socket_io_path: DEFAULT_SOCKET_IO_PATH.to_owned(),
        }
    }

    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = Some(http);
        self
    }

    #[cfg(feature = "streaming")]
    pub fn ws_origin(mut self, ws_origin: impl Into<String>) -> Self {
        self.ws_origin = ws_origin.into();
        self
    }

    #[cfg(feature = "streaming")]
    pub fn socket_io_path(mut self, socket_io_path: impl Into<String>) -> Self {
        self.socket_io_path = socket_io_path.into();
        self
    }

    pub fn build(self) -> Result<SendyClient, SendyError> {
        let api_key = self.api_key.trim().to_owned();
        if api_key.is_empty() {
            return Err(SendyError::EmptyApiKey);
        }

        Ok(SendyClient {
            api_key,
            base_url: Url::parse(&ensure_trailing_slash(&self.base_url))?,
            http: self.http.unwrap_or_default(),
            #[cfg(feature = "streaming")]
            ws_origin: self.ws_origin.trim_end_matches('/').to_owned(),
            #[cfg(feature = "streaming")]
            socket_io_path: self.socket_io_path,
        })
    }
}

async fn decode<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, SendyError> {
    let status = response.status();
    let payload = response.json::<Value>().await?;
    if status.is_success() {
        Ok(serde_json::from_value(payload)?)
    } else {
        Err(SendyError::api(status, payload))
    }
}

fn ensure_trailing_slash(value: &str) -> String {
    let trimmed = value.trim_end_matches('/');
    format!("{trimmed}/")
}

#[cfg(feature = "streaming")]
fn socket_io_url(origin: &str, path: &str) -> String {
    let origin = origin.trim_end_matches('/');
    let path = path.trim_matches('/');
    format!("{origin}/{path}/")
}
