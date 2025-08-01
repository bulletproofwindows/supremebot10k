use anyhow::Result;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::bs58;
use std::fs;
use std::path::Path;
use tracing::{info, warn};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletInfo {
    pub public_key: String,
    pub private_key: String, // Base58 encoded
    pub balance_sol: f64,
    pub last_updated: u64,
    pub backup_path: String,
}

pub struct WalletManager {
    wallet_info: Option<WalletInfo>,
    backup_dir: String,
}

impl WalletManager {
    pub fn new(backup_dir: &str) -> Self {
        Self {
            wallet_info: None,
            backup_dir: backup_dir.to_string(),
        }
    }

    /// Create a new wallet and save it to multiple backup locations
    pub async fn create_wallet(&mut self) -> Result<Keypair> {
        info!("🔐 Creating new offline wallet...");
        
        let keypair = Keypair::new();
        let public_key = keypair.pubkey().to_string();
        let private_key = bs58::encode(keypair.to_bytes()).into_string();
        
        let wallet_info = WalletInfo {
            public_key: public_key.clone(),
            private_key,
            balance_sol: 0.0,
            last_updated: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            backup_path: format!("{}/wallet_backup.txt", self.backup_dir),
        };
        
        // Save to multiple backup locations
        self.save_wallet_backup(&wallet_info).await?;
        
        self.wallet_info = Some(wallet_info.clone());
        
        info!("✅ Wallet created successfully!");
        info!("💳 Public Key: {}", public_key);
        info!("📁 Backup saved to: {}", wallet_info.backup_path);
        info!("💾 Offline backup created - wallet will never be lost!");
        
        Ok(keypair)
    }

    /// Load wallet from backup file
    pub async fn load_wallet(&mut self) -> Result<Keypair> {
        info!("🔍 Loading wallet from backup...");
        
        // Try to load from wallet.json first
        if Path::new("wallet.json").exists() {
            let wallet_content = fs::read_to_string("wallet.json")?;
            let wallet_info: WalletInfo = serde_json::from_str(&wallet_content)?;
            
            // Reconstruct keypair from private key
            let private_key_bytes = bs58::decode(&wallet_info.private_key).into_vec()?;
            let keypair = Keypair::from_bytes(&private_key_bytes)?;
            
            self.wallet_info = Some(wallet_info.clone());
            
            info!("✅ Wallet loaded successfully from wallet.json!");
            info!("💳 Public Key: {}", keypair.pubkey());
            info!("💰 Balance: {} SOL", wallet_info.balance_sol);
            
            return Ok(keypair);
        }
        
        // Fallback to backup file
        let backup_path = format!("{}/wallet_backup.txt", self.backup_dir);
        
        if !Path::new(&backup_path).exists() {
            warn!("📁 No wallet backup found, creating new wallet...");
            return self.create_wallet().await;
        }
        
        let backup_content = fs::read_to_string(&backup_path)?;
        let wallet_info: WalletInfo = serde_json::from_str(&backup_content)?;
        
        // Reconstruct keypair from private key
        let private_key_bytes = bs58::decode(&wallet_info.private_key).into_vec()?;
        let keypair = Keypair::from_bytes(&private_key_bytes)?;
        
        self.wallet_info = Some(wallet_info.clone());
        
        info!("✅ Wallet loaded successfully!");
        info!("💳 Public Key: {}", keypair.pubkey());
        info!("💰 Balance: {} SOL", wallet_info.balance_sol);
        
        Ok(keypair)
    }

    /// Save wallet backup to multiple locations
    async fn save_wallet_backup(&self, wallet_info: &WalletInfo) -> Result<()> {
        let backup_content = serde_json::to_string_pretty(wallet_info)?;
        
        // Primary backup location
        fs::create_dir_all(&self.backup_dir)?;
        fs::write(&wallet_info.backup_path, &backup_content)?;
        
        // Secondary backup in current directory
        fs::write("wallet_backup.txt", &backup_content)?;
        
        // Create human-readable backup
        let human_readable = format!(
            "🔐 SUPREMEBOT WALLET BACKUP\n\
            ==============================\n\
            📅 Created: {}\n\
            💳 Public Key: {}\n\
            🔑 Private Key: {}\n\
            💰 Balance: {} SOL\n\
            📁 Backup Path: {}\n\
            \n\
            ⚠️  IMPORTANT: Keep this file safe!\n\
            💡 You can restore this wallet anytime\n\
            📱 Use /balance in Telegram to check balance\n\
            ==============================",
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"),
            wallet_info.public_key,
            wallet_info.private_key,
            wallet_info.balance_sol,
            wallet_info.backup_path
        );
        
        fs::write("wallet_human_readable.txt", human_readable)?;
        
        info!("💾 Wallet backup saved to multiple locations:");
        info!("   📁 Primary: {}", wallet_info.backup_path);
        info!("   📁 Secondary: wallet_backup.txt");
        info!("   📄 Human-readable: wallet_human_readable.txt");
        
        Ok(())
    }

    /// Get wallet balance from RPC
    pub async fn get_balance(&self, rpc_url: &str) -> Result<f64> {
        if let Some(wallet_info) = &self.wallet_info {
            let client = reqwest::Client::new();
            let request_body = serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getBalance",
                "params": [wallet_info.public_key]
            });
            
            let response = client
                .post(rpc_url)
                .header("Content-Type", "application/json")
                .json(&request_body)
                .send()
                .await?;
            
            if response.status().is_success() {
                let response_json: serde_json::Value = response.json().await?;
                if let Some(result) = response_json.get("result") {
                    if let Some(value) = result.get("value") {
                        let lamports = value.as_u64().unwrap_or(0);
                        let balance_sol = lamports as f64 / 1_000_000_000.0;
                        return Ok(balance_sol);
                    }
                }
            }
        }
        
        Ok(0.0)
    }

    /// Update wallet balance
    pub async fn update_balance(&mut self, rpc_url: &str) -> Result<f64> {
        let balance = self.get_balance(rpc_url).await?;
        
        if let Some(wallet_info) = &mut self.wallet_info {
            wallet_info.balance_sol = balance;
            wallet_info.last_updated = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            
            // Update backup files
            let wallet_info_clone = wallet_info.clone();
            self.save_wallet_backup(&wallet_info_clone).await?;
        }
        
        Ok(balance)
    }

    /// Get wallet info for Telegram display
    pub fn get_wallet_info(&self) -> Option<WalletInfo> {
        self.wallet_info.clone()
    }

    /// Export wallet as text for offline storage
    pub fn export_wallet_text(&self) -> Result<String> {
        if let Some(wallet_info) = &self.wallet_info {
            let export_text = format!(
                "🔐 SUPREMEBOT WALLET EXPORT\n\
                ==============================\n\
                📅 Export Date: {}\n\
                💳 Public Key: {}\n\
                🔑 Private Key: {}\n\
                💰 Current Balance: {} SOL\n\
                📁 Backup Location: {}\n\
                \n\
                💡 INSTRUCTIONS:\n\
                • Save this text file securely\n\
                • You can restore this wallet anytime\n\
                • Use /balance in Telegram to check balance\n\
                • Never share your private key!\n\
                ==============================",
                chrono::Utc::now().format("%Y-%m-%d %H:%M:%S"),
                wallet_info.public_key,
                wallet_info.private_key,
                wallet_info.balance_sol,
                wallet_info.backup_path
            );
            
            Ok(export_text)
        } else {
            Err(anyhow::anyhow!("No wallet loaded"))
        }
    }

    /// Get wallet status for Telegram
    pub fn get_wallet_status(&self) -> String {
        if let Some(wallet_info) = &self.wallet_info {
            format!(
                "💳 **Wallet Status**\n\
                \n\
                🔑 **Public Key**: `{}`\n\
                💰 **Balance**: {:.6} SOL\n\
                📅 **Last Updated**: {}\n\
                📁 **Backup**: {}\n\
                \n\
                ✅ Wallet is loaded and ready for trading!\n\
                💡 Use /export_wallet to get offline backup",
                wallet_info.public_key,
                wallet_info.balance_sol,
                chrono::DateTime::from_timestamp(wallet_info.last_updated as i64, 0)
                    .unwrap()
                    .format("%Y-%m-%d %H:%M:%S"),
                wallet_info.backup_path
            )
        } else {
            "❌ **No wallet loaded**\n\nPlease create a wallet first.".to_string()
        }
    }
} 