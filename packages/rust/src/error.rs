use serde_json::Value;

#[derive(Debug, thiserror::Error)]
pub enum SendyError {
    #[error("SendyClient requires a non-empty API key")]
    EmptyApiKey,

    #[error("invalid URL: {0}")]
    Url(#[from] url::ParseError),

    #[error("request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("invalid API key header value: {0}")]
    InvalidHeaderValue(#[from] reqwest::header::InvalidHeaderValue),

    #[error("failed to decode JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Sendy API error {status}{code_suffix}")]
    Api {
        status: reqwest::StatusCode,
        code: Option<String>,
        payload: Value,
        code_suffix: String,
    },

    #[cfg(feature = "streaming")]
    #[error("streaming connection failed: {0}")]
    Streaming(#[from] rust_socketio::Error),
}

impl SendyError {
    pub(crate) fn api(status: reqwest::StatusCode, payload: Value) -> Self {
        let code = payload
            .get("error")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        let code_suffix = code
            .as_ref()
            .map(|value| format!(": {value}"))
            .unwrap_or_default();

        Self::Api {
            status,
            code,
            payload,
            code_suffix,
        }
    }
}
