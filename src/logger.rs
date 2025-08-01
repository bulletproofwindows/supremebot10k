use tracing::{info, warn, error, debug};

pub struct Logger;

impl Logger {
    pub fn init() {
        // Logging is already initialized in main.rs
        info!("📝 Logger initialized");
    }
    
    pub fn log_mev_opportunity(opportunity_id: &str, profit: f64) {
        info!("🎯 MEV Opportunity: {} - Profit: {:.6} SOL", opportunity_id, profit);
    }
    
    pub fn log_trade_execution(signature: &str, profit: f64) {
        info!("💰 Trade Executed: {} - Profit: {:.6} SOL", signature, profit);
    }
    
    pub fn log_error(message: &str) {
        error!("❌ Error: {}", message);
    }
} 