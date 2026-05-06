mod client;
mod error;
mod types;

pub use client::{
    SendyClient, SendyClientBuilder, DEFAULT_SENDY_API_V2_URL, DEFAULT_SENDY_WS_ORIGIN,
    DEFAULT_SOCKET_IO_PATH,
};
pub use error::SendyError;
pub use types::{Timeframe, TrackedWallet, WalletTradeEvent, WalletTradeStreamReady, WalletsResponse};
