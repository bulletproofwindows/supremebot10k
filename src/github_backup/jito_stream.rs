use anyhow::Result;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use futures_util::{SinkExt, StreamExt};
use tracing::{info, error, warn};
use std::sync::Arc;
use crate::config::Config;
use crate::mev_detector::MevDetector;
use serde_json::{json, Value};

#[derive(Clone)]
pub struct JitoStream {
    config: Config,
}

impl JitoStream {
    pub fn new(config: Config) -> Self {
        info!("🔗 Helius stream initialized with WebSocket: {}", config.helius_ws_url);
        Self { config }
    }

    pub async fn listen_for_bundles(&self, mev_detector: Arc<MevDetector>) -> Result<()> {
        info!("📡 Starting Helius transaction stream monitoring via WebSocket...");
        
        let mut attempt = 0;
        let max_attempts = 5;
        
        while attempt < max_attempts {
            attempt += 1;
            info!("🔌 Connecting to Helius WebSocket: {}", self.config.helius_ws_url);
            
            match connect_async(&self.config.helius_ws_url).await {
                Ok((ws_stream, _)) => {
                    info!("✅ Connected to Helius WebSocket successfully");
                    
                    let (mut write, mut read) = ws_stream.split();
                    
                    // Subscribe to Helius Solana transaction stream
                    let subscribe_msg = json!({
                        "jsonrpc": "2.0",
                        "id": 1,
                        "method": "logsSubscribe",
                        "params": [
                            {
                                "mentions": ["JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4", "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc", "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8", "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P"]
                            },
                            {
                                "commitment": "confirmed"
                            }
                        ]
                    });
                    
                    if let Err(e) = write.send(Message::Text(subscribe_msg.to_string())).await {
                        error!("❌ Failed to send subscription message: {}", e);
                        continue;
                    }
                    
                    info!("📡 Subscribed to Helius Solana transaction stream");
                    
                    while let Some(msg) = read.next().await {
                        match msg {
                            Ok(Message::Text(text)) => {
                                if let Ok(data) = serde_json::from_str::<Value>(&text) {
                                    if let Some(params) = data.get("params") {
                                        if let Some(result) = params.get("result") {
                                            if let Some(value) = result.get("value") {
                                                if let Some(signature) = value.get("signature") {
                                                    info!("📦 Received transaction from Helius: {}", signature);
                                                    
                                                    // Process transaction with MEV detector
                                                    // TODO: Implement proper transaction processing
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Ok(Message::Close(_)) => {
                                warn!("🔌 Helius WebSocket connection closed");
                                break;
                            }
                            Err(e) => {
                                error!("❌ Helius WebSocket error: {}", e);
                                break;
                            }
                            _ => {}
                        }
                    }
                }
                Err(e) => {
                    error!("❌ Helius WebSocket connection failed: {}", e);
                    
                    if attempt < max_attempts {
                        let delay = 2u64.pow(attempt as u32);
                        warn!("🔄 Reconnecting to Helius WebSocket in {} seconds (attempt {}/{})", delay, attempt, max_attempts);
                        tokio::time::sleep(tokio::time::Duration::from_secs(delay)).await;
                    }
                }
            }
        }
        
        error!("❌ Max reconnection attempts reached. Stopping Helius WebSocket stream.");
        Ok(())
    }
} 