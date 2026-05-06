#[cfg(feature = "streaming")]
use sendy_sdk::SendyClient;

#[cfg(feature = "streaming")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = SendyClient::new(std::env::var("SENDY_API_KEY")?)?;
    let wallet_address = std::env::var("SENDY_WALLET_ADDRESS")?;
    let _socket = client.connect_wallet_trade_stream(&wallet_address).await?;
    tokio::signal::ctrl_c().await?;
    Ok(())
}

#[cfg(not(feature = "streaming"))]
fn main() {
    eprintln!("Run with: cargo run --example stream --features streaming");
}
