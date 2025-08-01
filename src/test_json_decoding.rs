use solana_mev_bot::solana_client::SolanaRpcClient;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();
    
    info!("🧪 Starting JSON decoding test...");
    
    // Create RPC client
    let rpc_url = std::env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    
    let client = SolanaRpcClient::new(&rpc_url);
    
    // Test JSON decoding
    match client.test_json_decoding().await {
        Ok(_) => {
            info!("✅ All tests passed! JSON decoding is working correctly.");
        }
        Err(e) => {
            eprintln!("❌ Test failed: {}", e);
            std::process::exit(1);
        }
    }
    
    Ok(())
} 