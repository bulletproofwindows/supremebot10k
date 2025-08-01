use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use dotenv::dotenv;
use std::env;
use solana_sdk::pubkey::Pubkey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    // QuickNode + Lil' JIT for execution (bot's "arms")
    pub quicknode_rpc_url: String,
    pub quicknode_ws_url: String,
    pub jito_bundle_url: String,
    pub jito_tip: u64,
    pub max_jito_tip: u64,
    pub base_jito_tip: u64,
    
    // Helius for detection (bot's "eyes")
    pub helius_rpc_url: String,
    pub helius_ws_url: String,
    pub helius_parse_url: String,
    
    // General Solana RPC
    pub solana_rpc_url: String,
    
    // Wallet and trading parameters
    pub wallet_keypair_path: String,
    pub min_trade_size: u64,
    pub max_trade_size: u64,
    pub slippage_tolerance: f64,
    pub profit_threshold: u64,
    pub gas_limit: u64,
    pub token_denylist: Vec<String>,
    pub telegram_bot_token: String,
    pub telegram_chat_id: i64,
    pub dry_run: bool,
    
    // Advanced trading parameters
    pub max_cap_percent: f64,
    pub trading_mode: String,
    pub auto_slippage_adjustment: bool,
    pub min_profit_percent: f64,
    pub simulation_required: bool,
    pub front_run_only: bool,
    pub mempool_monitoring: bool,
    pub jito_stream_monitoring: bool,
    pub min_swap_amount_usd: f64,
    pub execution_timeout_seconds: u64,
    pub stuck_tx_timeout_seconds: u64,
    pub auto_update_check: bool,
    
    // QuickNode + Lil' JIT specific settings
    pub enable_sandwich_attacks: bool,
    pub enable_front_running: bool,
    pub enable_back_running: bool,
    pub enable_liquidation_sniping: bool,
    pub tip_based_inclusion: bool,
    pub atomic_bundle_execution: bool,
}

impl Config {
    pub fn load() -> Result<Self> {
        dotenv().ok();
        
        let config = Config {
            // QuickNode + Lil' JIT for execution (bot's "arms")
            quicknode_rpc_url: env::var("QUICKNODE_RPC_URL")
                .unwrap_or_else(|_| "https://icy-soft-paper.solana-mainnet.quiknode.pro/497b77e738e5520a8945a28c12a342eea4a90755/".to_string()),
            quicknode_ws_url: env::var("QUICKNODE_WS_URL")
                .unwrap_or_else(|_| "wss://icy-soft-paper.solana-mainnet.quiknode.pro/497b77e738e5520a8945a28c12a342eea4a90755/".to_string()),
            jito_bundle_url: env::var("JITO_BUNDLE_URL")
                .unwrap_or_else(|_| "https://mainnet.block-engine.jito.wtf".to_string()),
            jito_tip: env::var("JITO_TIP")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()
                .unwrap_or(1000),
            max_jito_tip: env::var("MAX_JITO_TIP")
                .unwrap_or_else(|_| "10000".to_string())
                .parse()
                .unwrap_or(10_000),
            base_jito_tip: env::var("BASE_JITO_TIP")
                .unwrap_or_else(|_| "500".to_string())
                .parse()
                .unwrap_or(500),
            
            // Helius for detection (bot's "eyes")
            helius_rpc_url: env::var("HELIUS_RPC_URL")
                .unwrap_or_else(|_| "https://rpc.helius.xyz/?api-key=73243d4f-a56e-45d4-8f7c-c3fc693893e3".to_string()),
            helius_ws_url: env::var("HELIUS_WS_URL")
                .unwrap_or_else(|_| "wss://rpc.helius.xyz/?api-key=73243d4f-a56e-45d4-8f7c-c3fc693893e3".to_string()),
            helius_parse_url: env::var("HELIUS_PARSE_URL")
                .unwrap_or_else(|_| "https://api.helius.xyz/v0/transactionParser".to_string()),
            
            // General Solana RPC
            solana_rpc_url: env::var("SOLANA_RPC_URL")
                .unwrap_or_else(|_| "https://rpc.helius.xyz/?api-key=73243d4f-a56e-45d4-8f7c-c3fc693893e3".to_string()),
            wallet_keypair_path: env::var("WALLET_KEYPAIR_PATH")
                .unwrap_or_else(|_| "wallet.json".to_string()),
            min_trade_size: env::var("MIN_TRADE_SIZE")
                .unwrap_or_else(|_| "1000000".to_string())
                .parse()
                .unwrap_or(1_000_000),
            max_trade_size: env::var("MAX_TRADE_SIZE")
                .unwrap_or_else(|_| "1000000000".to_string())
                .parse()
                .unwrap_or(1_000_000_000),
            slippage_tolerance: env::var("SLIPPAGE_TOLERANCE")
                .unwrap_or_else(|_| "0.03".to_string())
                .parse()
                .unwrap_or(0.03),
            profit_threshold: env::var("PROFIT_THRESHOLD")
                .unwrap_or_else(|_| "50000".to_string())
                .parse()
                .unwrap_or(50_000),
            gas_limit: env::var("GAS_LIMIT")
                .unwrap_or_else(|_| "10000".to_string())
                .parse()
                .unwrap_or(10_000),
            token_denylist: env::var("TOKEN_DENYLIST")
                .unwrap_or_else(|_| "".to_string())
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.trim().to_string())
                .collect(),
            telegram_bot_token: env::var("TELEGRAM_BOT_TOKEN")
                .unwrap_or_else(|_| "".to_string()),
            telegram_chat_id: env::var("TELEGRAM_CHAT_ID")
                .unwrap_or_else(|_| "0".to_string())
                .parse()
                .unwrap_or(0),
            dry_run: env::var("DRY_RUN")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
            
            // New critical parameters
            max_cap_percent: env::var("MAX_CAP_PERCENT")
                .unwrap_or_else(|_| "80.0".to_string())
                .parse()
                .unwrap_or(80.0),
            trading_mode: env::var("TRADING_MODE")
                .unwrap_or_else(|_| "front_run_only".to_string()),
            auto_slippage_adjustment: env::var("AUTO_SLIPPAGE_ADJUSTMENT")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),

            min_profit_percent: env::var("MIN_PROFIT_PERCENT")
                .unwrap_or_else(|_| "1.0".to_string())
                .parse()
                .unwrap_or(1.0),
            simulation_required: env::var("SIMULATION_REQUIRED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            front_run_only: env::var("FRONT_RUN_ONLY")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            mempool_monitoring: env::var("MEMPOOL_MONITORING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            jito_stream_monitoring: env::var("JITO_STREAM_MONITORING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            min_swap_amount_usd: env::var("MIN_SWAP_AMOUNT_USD")
                .unwrap_or_else(|_| "100.0".to_string())
                .parse()
                .unwrap_or(100.0),
            execution_timeout_seconds: env::var("EXECUTION_TIMEOUT_SECONDS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
            stuck_tx_timeout_seconds: env::var("STUCK_TX_TIMEOUT_SECONDS")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .unwrap_or(60),
            auto_update_check: env::var("AUTO_UPDATE_CHECK")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            
            // QuickNode + Lil' JIT specific settings
            enable_sandwich_attacks: env::var("ENABLE_SANDWICH_ATTACKS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            enable_front_running: env::var("ENABLE_FRONT_RUNNING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            enable_back_running: env::var("ENABLE_BACK_RUNNING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            enable_liquidation_sniping: env::var("ENABLE_LIQUIDATION_SNIPING")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
            tip_based_inclusion: env::var("TIP_BASED_INCLUSION")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            atomic_bundle_execution: env::var("ATOMIC_BUNDLE_EXECUTION")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
        };
        
        Ok(config)
    }
    
    /// Get supported DEX program IDs for MEV detection
    pub fn get_supported_dex_pubkeys(&self) -> Vec<Pubkey> {
        vec![
            // Jupiter (Standard Swap) - Verified active
            "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4".parse().unwrap(),
            
            // Orca Whirlpool (LP AMM) - Verified active
            "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc".parse().unwrap(),
            
            // Raydium AMM v4 (Standard Constant-Product Pool) - Verified active
            "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8".parse().unwrap(),
            
            // Pump.fun Launch Program - Verified active
            "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P".parse().unwrap(),
        ]
    }
    
    pub fn get_token_denylist(&self) -> HashSet<String> {
        self.token_denylist.iter().cloned().collect()
    }
    
    // New helper methods for critical features
    pub fn calculate_dynamic_capital_allocation(&self, wallet_balance: f64, confidence: f64) -> f64 {
        let base_allocation = wallet_balance * (self.max_cap_percent / 100.0);
        let confidence_multiplier = (confidence * 0.5) + 0.5; // 0.5 to 1.0
        base_allocation * confidence_multiplier
    }
    
    pub fn calculate_dynamic_slippage(&self, base_slippage: f64, impact_score: f64) -> f64 {
        if !self.auto_slippage_adjustment {
            return base_slippage;
        }
        
        let max_slippage = 0.08;
        let adjusted_slippage = base_slippage + (impact_score * (max_slippage - base_slippage));
        adjusted_slippage.min(max_slippage)
    }
    
    pub fn calculate_dynamic_jito_tip(&self, base_tip: u64, competition_level: f64, confidence: f64) -> u64 {
        let base_tip_f64 = base_tip as f64;
        let max_tip_f64 = self.max_jito_tip as f64;
        
        let competition_multiplier = 1.0 + (competition_level * 2.0); // 1.0 to 3.0
        let confidence_multiplier = 0.5 + (confidence * 0.5); // 0.5 to 1.0
        
        let dynamic_tip = base_tip_f64 * competition_multiplier * confidence_multiplier;
        dynamic_tip.min(max_tip_f64) as u64
    }
    
    pub fn is_profitable_trade(&self, net_profit: f64, capital_used: f64) -> bool {
        let min_profit_amount = capital_used * (self.min_profit_percent / 100.0);
        net_profit >= min_profit_amount
    }
    
    pub fn get_trading_mode(&self) -> TradingMode {
        match self.trading_mode.as_str() {
            "front_run_only" => TradingMode::FrontRunOnly,
            "arbitrage" => TradingMode::Arbitrage,
            "sandwich" => TradingMode::Sandwich,
            "all" => TradingMode::All,
            _ => TradingMode::FrontRunOnly,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TradingMode {
    FrontRunOnly,
    Arbitrage,
    Sandwich,
    All,
}
