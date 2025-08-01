use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::transaction::Transaction;

#[derive(Debug, Clone, Default)]
pub struct RuntimeConfig {
    pub dry_run: bool,
    pub paused: bool,
    pub slippage: f64,
    pub tip: u64,
    pub max_trade_size: u64,
    pub dry_run_balance: u64,
}

impl RuntimeConfig {
    pub fn get_available_dry_run_balance(&self) -> f64 {
        self.dry_run_balance as f64 / 1_000_000_000.0
    }
    
    pub fn deduct_from_dry_run_balance(&mut self, amount: u64) -> bool {
        if self.dry_run_balance >= amount {
            self.dry_run_balance -= amount;
            true
        } else {
            false
        }
    }
    
    pub fn add_to_dry_run_balance(&mut self, amount: u64) {
        self.dry_run_balance += amount;
    }
    
    pub fn calculate_dynamic_priority_fee(&self, base_fee: u64, network_congestion: f64) -> u64 {
        let congestion_multiplier = 1.0 + (network_congestion * 2.0);
        (base_fee as f64 * congestion_multiplier) as u64
    }
    
    pub fn calculate_capital_allocation(&self, opportunity_quality: f64, wallet_balance: f64) -> f64 {
        let base_allocation = wallet_balance * 0.5; // Start with 50%
        let quality_multiplier = 0.5 + (opportunity_quality * 0.5); // 0.5 to 1.0
        base_allocation * quality_multiplier
    }
}

// Enhanced MEV Detection Structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MevOpportunity {
    pub id: String,
    pub victim_signature: String,
    pub dex_name: String,
    pub program_id: String,
    pub estimated_profit: f64,
    pub gas_cost: f64,
    pub net_profit: f64,
    pub confidence_score: f64,
    pub impact_score: f64,
    pub competition_level: f64,
    pub execution_timing: ExecutionTiming,
    pub simulation_result: Option<SimulationResult>,
    pub capital_allocation: f64,
    pub dynamic_slippage: f64,
    pub dynamic_tip: u64,
    pub trading_mode: TradingMode,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExecutionTiming {
    pub expected_confirmation_time: u64,
    pub mempool_position: u64,
    pub block_timing_allows_clean_lead: bool,
    pub estimated_execution_delay: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    pub success: bool,
    pub expected_profit: f64,
    pub gas_used: u64,
    pub slippage_loss: f64,
    pub tip_cost: f64,
    pub net_result: f64,
    pub error_message: Option<String>,
    pub confidence_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontRunTransaction {
    pub signature: String,
    pub victim_signature: String,
    pub estimated_profit: f64,
    pub gas_cost: f64,
    pub tip_amount: u64,
    pub slippage_tolerance: f64,
    pub capital_used: f64,
    pub execution_timing: ExecutionTiming,
    pub status: TransactionStatus,
    pub submission_time: u64,
    pub confirmation_time: Option<u64>,
    pub actual_profit: Option<f64>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionStatus {
    pub status: String,
    pub slot: Option<u64>,
    pub confirmation_time: Option<u64>,
    pub error: Option<String>,
    pub is_stuck: bool,
    pub retry_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapTransaction {
    pub signature: String,
    pub program_id: String,
    pub dex_name: String,
    pub amount_usd: f64,
    pub token_in: String,
    pub token_out: String,
    pub slippage_tolerance: f64,
    pub timestamp: u64,
    pub instructions: Vec<Instruction>,
    pub is_front_runnable: bool,
    pub impact_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instruction {
    pub program_id: String,
    pub accounts: Vec<String>,
    pub data: Vec<u8>,
    pub instruction_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedSwap {
    pub transaction: SwapTransaction,
    pub mev_opportunity: Option<MevOpportunity>,
    pub simulation_result: Option<SimulationResult>,
    pub is_profitable: bool,
    pub rejection_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JitoBundle {
    pub bundle_id: String,
    pub transactions: Vec<String>,
    pub tip_amount: u64,
    pub submission_time: u64,
    pub status: BundleStatus,
    pub slot: Option<u64>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleStatus {
    pub status: String,
    pub accepted: bool,
    pub rejected_reason: Option<String>,
    pub slot: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DexProgram {
    pub program_id: String,
    pub name: String,
    pub version: String,
    pub is_active: bool,
    pub last_seen: u64,
    pub transaction_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolState {
    pub pool_address: String,
    pub token_a: String,
    pub token_b: String,
    pub reserve_a: u64,
    pub reserve_b: u64,
    pub fee_rate: f64,
    pub last_update: u64,
}

// Enhanced Rate Limiting and Network Monitoring
#[derive(Debug, Clone)]
pub struct RateLimiter {
    pub max_per_block: u32,
    pub current_block_transactions: u32,
    pub last_block_slot: u64,
    pub message_rate_limit: u32,
    pub last_message_time: u64,
    pub message_count: u32,
    pub error_count: u32,
    pub last_error_time: u64,
}

impl RateLimiter {
    pub fn new(max_per_block: u32) -> Self {
        Self {
            max_per_block,
            current_block_transactions: 0,
            last_block_slot: 0,
            message_rate_limit: 30, // 30 messages per minute
            last_message_time: 0,
            message_count: 0,
            error_count: 0,
            last_error_time: 0,
        }
    }
    
    pub fn can_process_transaction(&mut self, current_slot: u64) -> bool {
        if current_slot != self.last_block_slot {
            self.current_block_transactions = 0;
            self.last_block_slot = current_slot;
        }
        
        if self.current_block_transactions < self.max_per_block {
            self.current_block_transactions += 1;
            true
        } else {
            false
        }
    }
    
    pub fn can_send_message(&mut self) -> bool {
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        if current_time - self.last_message_time >= 60 {
            self.message_count = 0;
            self.last_message_time = current_time;
        }
        
        if self.message_count < self.message_rate_limit {
            self.message_count += 1;
            true
        } else {
            false
        }
    }
    
    pub fn record_error(&mut self) {
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        self.error_count += 1;
        self.last_error_time = current_time;
    }
}

#[derive(Debug, Clone)]
pub struct NetworkConditions {
    pub current_slot: u64,
    pub network_congestion: f64,
    pub average_block_time: f64,
    pub mempool_size: u32,
    pub priority_fee_multiplier: f64,
    pub last_update: u64,
}

impl NetworkConditions {
    pub fn new() -> Self {
        Self {
            current_slot: 0,
            network_congestion: 0.0,
            average_block_time: 0.4,
            mempool_size: 0,
            priority_fee_multiplier: 1.0,
            last_update: 0,
        }
    }
    
    pub fn update(&mut self, slot: u64, congestion: f64) {
        self.current_slot = slot;
        self.network_congestion = congestion;
        self.priority_fee_multiplier = 1.0 + (congestion * 2.0);
        self.last_update = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }
}

#[derive(Debug, Clone)]
pub struct SlippageAnalysis {
    pub base_slippage: f64,
    pub dynamic_slippage: f64,
    pub impact_score: f64,
    pub pool_depth: f64,
    pub trade_size_impact: f64,
    pub recommended_slippage: f64,
}

#[derive(Debug, Clone)]
pub struct TimingAnalysis {
    pub expected_confirmation_time: u64,
    pub mempool_position: u64,
    pub block_timing_allows_clean_lead: bool,
    pub estimated_execution_delay: u64,
    pub recommended_timing: u64,
}

// Trading Mode Enum
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TradingMode {
    FrontRunOnly,
    Arbitrage,
    Sandwich,
    All,
}

// Enhanced Trading Stats
#[derive(Debug, Clone, Default)]
pub struct TradingStats {
    pub total_trades: u64,
    pub successful_trades: u64,
    pub total_profit: u64,
    pub last_trade_time: u64,
    pub messages_sent: u64,
    pub errors_count: u64,
    pub simulation_count: u64,
    pub simulation_success_rate: f64,
    pub average_profit_per_trade: f64,
    pub total_gas_spent: u64,
    pub total_tips_spent: u64,
    pub stuck_transactions: u64,
    pub rejected_opportunities: u64,
    pub rejection_reasons: HashMap<String, u64>,
}

// Execution Safeguards
#[derive(Debug, Clone)]
pub struct ExecutionSafeguards {
    pub simulation_required: bool,
    pub min_wallet_balance: u64,
    pub max_slippage_tolerance: f64,
    pub max_tip_amount: u64,
    pub execution_timeout_seconds: u64,
    pub stuck_tx_timeout_seconds: u64,
    pub stuck_transactions: HashMap<String, u64>,
}

impl ExecutionSafeguards {
    pub fn new() -> Self {
        Self {
            simulation_required: true,
            min_wallet_balance: 10_000_000, // 0.01 SOL
            max_slippage_tolerance: 0.08,
            max_tip_amount: 1_000_000, // 0.001 SOL
            execution_timeout_seconds: 30,
            stuck_tx_timeout_seconds: 60,
            stuck_transactions: HashMap::new(),
        }
    }
    
    pub fn is_transaction_stuck(&self, signature: &str) -> bool {
        if let Some(submission_time) = self.stuck_transactions.get(signature) {
            let current_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            current_time - submission_time > self.stuck_tx_timeout_seconds
        } else {
            false
        }
    }
    
    pub fn mark_transaction_stuck(&mut self, signature: String) {
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.stuck_transactions.insert(signature, current_time);
    }
    
    pub fn clear_stuck_transaction(&mut self, signature: &str) {
        self.stuck_transactions.remove(signature);
    }
}

// Auto-Update Detection
#[derive(Debug, Clone)]
pub struct AutoUpdateDetector {
    pub last_dex_check: u64,
    pub last_rpc_check: u64,
    pub known_dex_programs: HashMap<String, String>,
    pub known_rpc_endpoints: Vec<String>,
    pub update_check_interval: u64,
}

impl AutoUpdateDetector {
    pub fn new() -> Self {
        Self {
            last_dex_check: 0,
            last_rpc_check: 0,
            known_dex_programs: HashMap::new(),
            known_rpc_endpoints: vec![
                "https://api.mainnet-beta.solana.com".to_string(),
                "https://solana-api.projectserum.com".to_string(),
            ],
            update_check_interval: 3600, // 1 hour
        }
    }
    
    pub fn should_check_for_updates(&self) -> bool {
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        current_time - self.last_dex_check > self.update_check_interval ||
        current_time - self.last_rpc_check > self.update_check_interval
    }
}

#[derive(Debug, Clone)]
pub struct DexInfo {
    pub dex_name: String,
    pub program_id: String,
    pub estimated_value: f64,
    pub token_in: String,
    pub token_out: String,
} 