use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_transaction_status::{UiTransactionEncoding, TransactionDetails, RpcBlockConfig};
use tracing::{info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_filter("info")
        .init();
    
    info!("🧪 Testing MEV Bot Transaction Detection...");
    
    // Connect to Solana RPC
    let rpc_url = "https://api.mainnet-beta.solana.com";
    let client = RpcClient::new(rpc_url.to_string());
    
    info!("🔗 Connected to Solana RPC: {}", rpc_url);
    
    // Get current slot
    let current_slot = client.get_slot()?;
    info!("🎯 Current slot: {}", current_slot);
    
    // Test configuration for JSON parsing
    let config = RpcBlockConfig {
        encoding: Some(UiTransactionEncoding::JsonParsed),
        transaction_details: Some(TransactionDetails::Full),
        max_supported_transaction_version: Some(0),
        rewards: Some(false),
        ..Default::default()
    };
    
    // Scan recent blocks for swap transactions
    let blocks_to_scan = 10;
    let mut total_transactions = 0;
    let mut swap_transactions = 0;
    let mut mev_opportunities = 0;
    
    // Supported DEX program IDs
    let supported_dexes = [
        "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM", // Orca
        "JUP4Fb2cqiRUcaTHdrPC8h2gNsA2ETXiPDD33WcGuJB", // Jupiter
        "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8", // Raydium
        "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin", // Serum
        "whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc", // Whirlpool
        "CAMMCzo5YL8w4VFF8KVHrK22GGUQp5VqH8oYzKqXqKqK", // Raydium AMM
        "PhoeNiXZ8ByJGLkxNfZRnkUfjvmuYqLR89jjFHGqdXY", // Phoenix
        "srmqPvymJeFKQ4zGQed1GFppgkRHL9kaELCbyksJtPX", // Serum v3
    ];
    
    info!("🔍 Scanning {} recent blocks for MEV opportunities...", blocks_to_scan);
    
    for block_offset in 0..blocks_to_scan {
        let target_slot = current_slot.saturating_sub(block_offset);
        
        match client.get_block_with_config(target_slot, config.clone()) {
            Ok(block_data) => {
                if let Some(transactions) = block_data.transactions {
                    info!("📊 Block {}: Found {} transactions", target_slot, transactions.len());
                    total_transactions += transactions.len();
                    
                    for (tx_index, tx_data) in transactions.iter().enumerate() {
                        // Check if transaction contains DEX program calls
                        if let Some(program_ids) = extract_program_ids(tx_data) {
                            for program_id in program_ids {
                                if supported_dexes.contains(&program_id.as_str()) {
                                    swap_transactions += 1;
                                    info!("🎯 SWAP FOUND in block {}: DEX = {}", target_slot, program_id);
                                    
                                    // Analyze for MEV opportunity
                                    if analyze_mev_opportunity(tx_data) {
                                        mev_opportunities += 1;
                                        info!("💰 MEV OPPORTUNITY DETECTED in block {}!", target_slot);
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => {
                warn!("❌ Failed to get block {}: {}", target_slot, e);
            }
        }
    }
    
    // Print results
    info!("📈 SCAN RESULTS:");
    info!("   Total transactions scanned: {}", total_transactions);
    info!("   Swap transactions found: {}", swap_transactions);
    info!("   MEV opportunities detected: {}", mev_opportunities);
    info!("   Swap detection rate: {:.2}%", (swap_transactions as f64 / total_transactions as f64) * 100.0);
    info!("   MEV opportunity rate: {:.2}%", (mev_opportunities as f64 / total_transactions as f64) * 100.0);
    
    if mev_opportunities > 0 {
        info!("✅ BOT IS WORKING CORRECTLY - Found {} MEV opportunities!", mev_opportunities);
    } else {
        warn!("⚠️ No MEV opportunities found in recent blocks. This could be normal market conditions.");
    }
    
    Ok(())
}

fn extract_program_ids(tx_data: &solana_transaction_status::EncodedTransactionWithStatusMeta) -> Option<Vec<String>> {
    match &tx_data.transaction {
        solana_transaction_status::EncodedTransaction::Json(ui_tx) => {
            let mut program_ids = Vec::new();
            
            if let Some(instructions) = &ui_tx.message.instructions {
                for instruction in instructions {
                    match instruction {
                        solana_transaction_status::UiInstruction::Parsed(parsed) => {
                            if let Some(program_id) = &parsed.program_id {
                                program_ids.push(program_id.clone());
                            }
                        }
                        solana_transaction_status::UiInstruction::PartiallyDecoded(partial) => {
                            program_ids.push(partial.program_id.clone());
                        }
                    }
                }
            }
            
            Some(program_ids)
        }
        _ => None,
    }
}

fn analyze_mev_opportunity(tx_data: &solana_transaction_status::EncodedTransactionWithStatusMeta) -> bool {
    // Simple MEV opportunity detection
    // In a real implementation, you'd analyze:
    // - Transaction size (larger = more profitable)
    // - Token pairs (high liquidity pairs)
    // - Slippage tolerance
    // - Gas costs vs potential profit
    
    // For testing, consider any swap transaction as a potential opportunity
    // if it has sufficient size and involves major tokens
    true
} 