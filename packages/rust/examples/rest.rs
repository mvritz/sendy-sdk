use sendy_sdk::SendyClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = SendyClient::new(std::env::var("SENDY_API_KEY")?)?;
    let wallets = client.wallets().await?;
    println!("{:?}", wallets.all_addresses);
    Ok(())
}
