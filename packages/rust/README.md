# sendy-sdk

Rust SDK for Sendy's documented `/api/v2/sdk/*` API key surface.

```toml
sendy-sdk = "0.1"
```

```rs
use sendy_sdk::SendyClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = SendyClient::new(std::env::var("SENDY_API_KEY")?)?;
    let wallets = client.wallets().await?;
    println!("{:?}", wallets.all_addresses);
    Ok(())
}
```

Enable the optional `streaming` feature for Socket.IO wallet trade streams:

```toml
sendy-sdk = { version = "0.1", features = ["streaming"] }
```
