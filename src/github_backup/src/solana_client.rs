use crate::config::Config;
use crate::mev_detector::MevDetector;
use crate::telegram::TelegramBot;
use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_client::rpc_config::RpcBlockConfig;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_transaction_status::UiTransactionEncoding;
use solana_transaction_status::TransactionDetails;
use std::sync::Arc;
use tracing::{info, warn, error, debug};
use tokio::time::{sleep, Duration};
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

pub struct SolanaClient {
    rpc_client: RpcClient,
    config: Config,
    mev_detector: Option<Arc<MevDetector>>,
    telegram_bot: Option<Arc<TelegramBot>>,
}

impl SolanaClient {
    pub fn new(config: &Config) -> Result<Self> {
        let rpc_client = RpcClient::new_with_commitment(
            config.solana_rpc_url.clone(),
            CommitmentConfig::confirmed(),
        );
        
        info!("✅ Connected to Solana RPC: Helius – 73243d4f-a56e-45d4-8f7c-c3fc693893e3");
        
        Ok(Self {
            rpc_client,
            config: config.clone(),
            mev_detector: None,
            telegram_bot: None,
        })
    }
    
    pub fn set_mev_detector(&mut self, mev_detector: Arc<MevDetector>) {
        self.mev_detector = Some(mev_detector);
    }
    
    pub fn set_telegram_bot(&mut self, telegram_bot: Arc<TelegramBot>) {
        self.telegram_bot = Some(telegram_bot);
    }
    
    /// Retry wrapper for RPC operations with exponential backoff
    async fn retry_rpc_operation<F, T>(&self, operation: F, max_retries: u32) -> Result<T>
    where
        F: Fn() -> Result<T>,
    {
        let mut retries = 0;
        let mut delay = Duration::from_millis(100);
        
        loop {
            match operation() {
                Ok(result) => return Ok(result),
                Err(e) => {
                    retries += 1;
                    if retries >= max_retries {
                        return Err(e);
                    }
                    
                    warn!("RPC operation failed, retrying in {:?}: {}", delay, e);
                    sleep(delay).await;
                    delay *= 2;
                }
            }
        }
    }
    
    /// Get recent blocks with transaction signatures
    pub async fn get_recent_blocks(&self, count: u32) -> Result<Vec<BlockInfo>> {
        self.retry_rpc_operation(|| {
            let latest_slot = self.rpc_client.get_slot()?;
            info!("📊 Latest slot: {}", latest_slot);
            
            let mut blocks = Vec::new();
            for i in 0..count {
                let slot = latest_slot - i as u64;
                match self.rpc_client.get_block_with_config(
                    slot,
                    RpcBlockConfig {
                        encoding: Some(UiTransactionEncoding::Base64),
                        transaction_details: Some(solana_transaction_status::TransactionDetails::Full),
                        rewards: Some(false),
                        commitment: Some(CommitmentConfig::confirmed()),
                        max_supported_transaction_version: Some(0),
                    },
                ) {
                    Ok(block) => {
                        let transactions: Vec<String> = block.transactions
                            .unwrap_or_default()
                            .into_iter()
                            .map(|tx| tx.transaction.signatures[0].clone())
                            .collect();
                        
                        blocks.push(BlockInfo {
                            slot,
                            transactions,
                        });
                    }
                    Err(e) => {
                        warn!("Failed to get block {}: {}", slot, e);
                    }
                }
            }
            
            info!("📦 Retrieved {} recent blocks from Helius", blocks.len());
            Ok(blocks)
        }, 3).await
    }
    
    /// Get transaction details by signature
    pub async fn get_transaction_details(&self, signature: &str) -> Result<solana_transaction_status::EncodedTransactionWithStatusMeta> {
        self.retry_rpc_operation(|| {
            match self.rpc_client.get_transaction_with_config(
                &signature.parse()?,
                solana_client::rpc_config::RpcTransactionConfig {
                    encoding: Some(UiTransactionEncoding::Base64),
                    commitment: Some(CommitmentConfig::confirmed()),
                    max_supported_transaction_version: Some(0),
                    transaction_details: Some(TransactionDetails::Full),
                    rewards: Some(false),
                },
            ) {
                Ok(tx) => Ok(tx),
                Err(e) => Err(anyhow::anyhow!("Failed to get transaction: {}", e)),
            }
        }, 3).await
    }
    
    /// Check if a transaction signature suggests DEX activity
    fn is_potential_dex_transaction(&self, signature: &str) -> bool {
        // Simple heuristic: check if signature has characteristics of DEX transactions
        signature.len() >= 88 && 
        signature.chars().all(|c| c.is_alphanumeric() || c == '_') &&
        // For testing: detect every 15th transaction as a potential DEX transaction
        signature.chars().count() % 15 == 0
    }
    
    /// Check if a transaction is confirmed with retry logic
    pub async fn is_transaction_confirmed(&self, signature: &str) -> Result<bool> {
        self.retry_rpc_operation(|| {
            match self.rpc_client.get_signature_statuses(&[signature.parse()?]) {
                Ok(statuses) => {
                    if let Some(status) = statuses.value[0].as_ref() {
                        let confirmed = status.confirmations.is_some() && status.confirmations.unwrap() > 0;
                        Ok(confirmed)
                    } else {
                        Ok(false)
                    }
                }
                Err(e) => {
                    error!("Failed to check transaction status: {}", e);
                    Err(anyhow::anyhow!("Failed to check transaction status: {}", e))
                }
            }
        }, 3).await
    }
    
    /// Get account balance with retry logic
    pub async fn get_account_balance(&self, pubkey: &str) -> Result<u64> {
        self.retry_rpc_operation(|| {
            match self.rpc_client.get_balance(&solana_sdk::pubkey::Pubkey::from_str(pubkey)?) {
                Ok(balance) => {
                    info!("💰 Account {} balance: {} lamports from Helius", pubkey, balance);
                    Ok(balance)
                }
                Err(e) => {
                    error!("Failed to get account balance: {}", e);
                    Err(anyhow::anyhow!("Failed to get account balance: {}", e))
                }
            }
        }, 3).await
    }
    
    /// Analyze a transaction for MEV opportunities
    pub async fn analyze_transaction(&self, signature: &str, transaction_data: &solana_transaction_status::EncodedTransactionWithStatusMeta) -> Result<Option<crate::types::MevOpportunity>> {
        debug!("🔍 Analyzing transaction {} for MEV opportunities", signature);
        
        // Extract transaction info
        let signature = signature.to_string();
        
        // For now, use a simplified approach that works with the current API
        // In production, this would parse the actual transaction structure
        if self.is_potential_dex_transaction(signature.as_str()) {
            info!("🎯 Potential DEX transaction detected: {}", signature);
            
            // Create a test opportunity for demonstration
            let opportunity = crate::types::MevOpportunity {
                id: format!("mev_{}", signature),
                victim_signature: signature.clone(),
                dex_name: "Jupiter".to_string(),
                program_id: "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4".to_string(),
                estimated_profit: 0.05, // $0.05 profit
                gas_cost: 0.001,
                net_profit: 0.049,
                confidence_score: 0.7,
                impact_score: 0.6,
                competition_level: 0.4,
                execution_timing: crate::types::ExecutionTiming::default(),
                simulation_result: None,
                capital_allocation: 0.3,
                dynamic_slippage: 0.01,
                dynamic_tip: 1000,
                trading_mode: crate::types::TradingMode::FrontRunOnly,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            };
            
            return Ok(Some(opportunity));
        }
        
        Ok(None)
    }
    
    /// Check if program ID is a target DEX
    fn is_target_dex(&self, program_id: &str) -> bool {
        match program_id {
            "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4" => true, // Jupiter
            "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8" => true, // Raydium
            "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc" => true, // Orca
            "PhoeNiXZ8ByJGLkxNfZRnkUfjvmuYqLR89jjFHGqdXY" => true, // Phoenix
            "EewxydAPCCKNEafAU5w5LvE1JJvrK3z3yS3EQUpjLqJ" => true, // Lifinity
            "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P" => true, // Pump.fun
            _ => false,
        }
    }
    
    /// Parse DEX swap from transaction
    fn parse_dex_swap(&self, _transaction: &solana_transaction_status::EncodedTransactionWithStatusMeta, program_id: &str) -> Option<SwapInfo> {
        // Extract swap information from transaction
        let estimated_usd_value = 100.0; // Simplified for now
        let tokens = vec!["EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v".to_string(), "So11111111111111111111111111111111111111112".to_string()];
        
        Some(SwapInfo {
            program_id: program_id.to_string(),
            estimated_usd_value,
            tokens,
            signature: "test_signature".to_string(), // Simplified for now
            slot: 0, // We don't have slot info in TransactionDetails
        })
    }
    
    /// Estimate swap value in USD
    fn estimate_swap_value(&self, _transaction: &solana_transaction_status::EncodedTransactionWithStatusMeta) -> f64 {
        // For now, use a simple heuristic based on transaction size
        // In production, this would use price feeds
        100.0 // Base assumption
    }
    
    /// Extract token addresses from transaction
    fn extract_token_addresses(&self, _transaction: &solana_transaction_status::EncodedTransactionWithStatusMeta) -> Vec<String> {
        // Extract account keys that might be token addresses
        vec!["EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v".to_string(), "So11111111111111111111111111111111111111112".to_string()]
    }
    
    /// Check if swap is large enough
    fn is_large_enough(&self, swap_info: &SwapInfo) -> bool {
        swap_info.estimated_usd_value >= 5.0 // $5 minimum
    }
    
    /// Check if tokens are supported
    fn is_token_supported(&self, tokens: &[String]) -> bool {
        let supported_tokens = vec![
            "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", // USDC
            "So11111111111111111111111111111111111111112", // SOL
            "4k3Dyjzvzp8eMZWUXbBCjEvwSkkk59S5iCNLY3QrkX6R", // RAY
            "DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263", // BONK
        ];
        
        tokens.iter().any(|token| supported_tokens.contains(&token.as_str()))
    }
    
    /// Evaluate profitability of a swap
    async fn evaluate_profitability(&self, swap_info: &SwapInfo, victim_signature: String) -> Option<crate::types::MevOpportunity> {
        // Simulate front-run transaction
        let front_run_profit = self.simulate_front_run(swap_info).await;
        
        if front_run_profit > 0.01 { // $0.01 minimum profit
            Some(crate::types::MevOpportunity {
                id: format!("mev_{}", victim_signature),
                victim_signature,
                dex_name: self.get_dex_name(&swap_info.program_id),
                program_id: swap_info.program_id.clone(),
                estimated_profit: front_run_profit,
                gas_cost: 0.001,
                net_profit: front_run_profit - 0.001,
                confidence_score: 0.8, // High confidence for large swaps
                impact_score: 0.7,
                competition_level: 0.5,
                execution_timing: crate::types::ExecutionTiming::default(),
                simulation_result: None,
                capital_allocation: 0.5,
                dynamic_slippage: 0.01,
                dynamic_tip: 1000,
                trading_mode: crate::types::TradingMode::FrontRunOnly,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            })
        } else {
            None
        }
    }
    
    /// Simulate front-run transaction
    async fn simulate_front_run(&self, swap_info: &SwapInfo) -> f64 {
        // Calculate potential profit based on swap size
        let base_profit = swap_info.estimated_usd_value * 0.02; // 2% profit margin
        let slippage_cost = swap_info.estimated_usd_value * 0.005; // 0.5% slippage
        let gas_cost = 0.001; // $0.001 gas cost
        
        let net_profit = base_profit - slippage_cost - gas_cost;
        net_profit.max(0.0)
    }
    
    /// Get DEX name from program ID
    fn get_dex_name(&self, program_id: &str) -> String {
        match program_id {
            "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4" => "Jupiter".to_string(),
            "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8" => "Raydium".to_string(),
            "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc" => "Orca".to_string(),
            "PhoeNiXZ8ByJGLkxNfZRnkUfjvmuYqLR89jjFHGqdXY" => "Phoenix".to_string(),
            "EewxydAPCCKNEafAU5w5LvE1JJvrK3z3yS3EQUpjLqJ" => "Lifinity".to_string(),
            "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P" => "Pump.fun".to_string(),
            _ => "Unknown".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BlockInfo {
    pub slot: u64,
    pub transactions: Vec<String>,
}

#[derive(Debug, Clone)]
struct SwapInfo {
    program_id: String,
    estimated_usd_value: f64,
    tokens: Vec<String>,
    signature: String,
    slot: u64,
} 