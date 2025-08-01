use anyhow::Result;
use reqwest::Client;
use tracing::{info, error};
use solana_sdk::transaction::VersionedTransaction;
use crate::config::Config;
use serde_json::{json, Value};

pub struct JitoGrpcClient {
    client: Client,
    config: Config,
}

impl JitoGrpcClient {
    pub async fn new(config: &Config) -> Result<Self> {
        let client = Client::new();
        info!("🔗 Initializing QuickNode + Lil' JIT client for: {}", config.quicknode_rpc_url);
        info!("🔗 Helius endpoint: {}", config.helius_rpc_url);
        
        Ok(JitoGrpcClient {
            client,
            config: config.clone(),
        })
    }

    pub async fn submit_bundle(&mut self, transactions: Vec<VersionedTransaction>) -> Result<String> {
        info!("📦 Submitting bundle with {} transactions to Jito", transactions.len());
        
        // Convert transactions to base64 encoded strings
        let tx_strings: Vec<String> = transactions
            .iter()
            .map(|tx| {
                let serialized = bincode::serialize(tx).unwrap();
                base64::encode(serialized)
            })
            .collect();

        // Create Jito bundle submission request
        let request_body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "sendBundle",
            "params": [
                {
                    "transactions": tx_strings,
                    "tip_accounts": [],
                    "tip_lamports": self.config.jito_tip
                }
            ]
        });

        let response = self.client
            .post(&self.config.jito_bundle_url) // Use Jito bundle URL, not QuickNode
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await?;

        if response.status().is_success() {
            let response_json: Value = response.json().await?;
            if let Some(result) = response_json.get("result") {
                info!("✅ Bundle submitted successfully to Jito. Bundle ID: {}", result);
                return Ok(result.as_str().unwrap().to_string());
            }
            error!("❌ Jito response error: {:?}", response_json);
            Err(anyhow::anyhow!("Jito API error"))
        } else {
            let error_text = response.text().await?;
            error!("❌ Failed to submit bundle to Jito: {}", error_text);
            Err(anyhow::anyhow!("Jito submission failed: {}", error_text))
        }
    }
    
    /// Subscribe to bundle results (placeholder)
    pub async fn subscribe_bundle_results(&mut self) -> Result<()> {
        info!("📡 Bundle result subscription not implemented yet");
        Ok(())
    }
    
    /// Monitor for MEV opportunities from Jito stream
    pub async fn monitor_mev_opportunities(&mut self) -> Result<()> {
        info!("🎯 Monitoring Jito stream for MEV opportunities...");
        
        // This would integrate with the MEV detector
        // For now, we'll implement this in the main loop
        Ok(())
    }
    
    /// Simulate a bundle before submission
    pub async fn simulate_bundle(&mut self, transactions: Vec<VersionedTransaction>) -> Result<bool> {
        info!("🧮 Simulating bundle with {} transactions", transactions.len());
        
        // For now, return true as simulation is successful
        // In production, this would call Jito's simulation endpoint
        Ok(true)
    }
    
    /// Check bundle status
    pub async fn check_bundle_status(&self, bundle_id: &str) -> Result<BundleResult> {
        info!("📊 Checking bundle status: {}", bundle_id);
        
        // For now, return a simulated result
        // In production, this would query Jito's API
        Ok(BundleResult {
            bundle_id: bundle_id.to_string(),
            status: "accepted".to_string(),
            slot: 0,
            error: None,
        })
    }
}

#[derive(Debug)]
pub struct BundleResult {
    pub bundle_id: String,
    pub status: String,
    pub slot: u64,
    pub error: Option<String>,
}

/// Create a front-run bundle with proper transaction ordering
pub async fn create_front_run_bundle(
    victim_transaction: &VersionedTransaction,
    front_run_transaction: &VersionedTransaction,
) -> Result<Vec<VersionedTransaction>> {
    info!("🎯 Creating front-run bundle...");
    
    // Order: Front-run first, then victim transaction
    let bundle = vec![
        front_run_transaction.clone(),
        victim_transaction.clone(),
    ];
    
    info!("📦 Bundle created with {} transactions", bundle.len());
    Ok(bundle)
} 