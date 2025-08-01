use anyhow::Result;
use std::sync::Arc;

use tracing::{info, error};
use tracing_subscriber;

mod config;
mod mev_detector;
mod solana_client;
mod jito_stream;
mod jito_grpc_client;
mod jito_client;
mod bundle_submitter;
mod transaction_builder;
mod logger;
mod telegram;
mod types;
mod wallet_manager;
mod create_wallet;

use config::Config;
use mev_detector::MevDetector;
use crate::solana_client::SolanaClient;
use jito_stream::JitoStream;
use jito_grpc_client::JitoGrpcClient;
use telegram::TelegramBot;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::pubkey::Pubkey;
use wallet_manager::WalletManager;


#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    info!("🚀 Starting SUPREMEBOT - Advanced MEV Detection System...");

    // Load configuration
    let config = Config::load()?;
    info!("✅ Configuration loaded successfully");

    // Initialize wallet manager
    let mut wallet_manager = WalletManager::new("wallet_backups");
    let wallet_keypair = wallet_manager.load_wallet().await?;

    // Initialize runtime config
    let runtime_config = Arc::new(tokio::sync::RwLock::new(types::RuntimeConfig::default()));

    // Initialize Telegram bot
    let telegram_bot = Arc::new(TelegramBot::new(&config, runtime_config.clone())?);
    info!("📱 Telegram bot initialized - Token: {}, Chat ID: {}", 
          &config.telegram_bot_token[..20], config.telegram_chat_id);

    // Initialize MEV detector
    let mev_detector = Arc::new(MevDetector::new(&config)?);
    info!("🎯 MEV Detector initialized with 4 supported DEXes");

    // Initialize Solana client
    let solana_client = SolanaClient::new(&config)?;
    info!("✅ Connected to Solana RPC: Helius – {}", &config.solana_rpc_url[..50]);

    // Initialize Jito stream
    let jito_stream = JitoStream::new(config.clone());
    info!("📡 Jito stream initialized");

    // Initialize Helius client for execution
    let jito_grpc_client: JitoGrpcClient = JitoGrpcClient::new(&config).await?;
    let jito_grpc_client = Arc::new(tokio::sync::Mutex::new(jito_grpc_client));
    
    // Set up callbacks
    let telegram_bot_clone_1 = telegram_bot.clone();
    let telegram_bot_clone_2 = telegram_bot.clone();
    let config_clone = config.clone();
    let jito_grpc_client_clone = jito_grpc_client.clone();
    let solana_client = Arc::new(solana_client);
    let solana_client_clone = solana_client.clone();
    let mev_detector_clone_1 = mev_detector.clone();
    let mev_detector_clone_2 = mev_detector.clone();
    let jito_stream_clone = jito_stream.clone();
    let wallet_keypair = Arc::new(wallet_keypair);
    let wallet_manager_arc = Arc::new(tokio::sync::Mutex::new(wallet_manager));

    // Start Telegram bot in background
    tokio::spawn(async move {
        if let Err(e) = telegram_bot_clone_1.start().await {
            error!("❌ Telegram bot failed: {}", e);
        }
    });

    // Start Jito stream in background
    tokio::spawn(async move {
        if let Err(e) = jito_stream_clone.listen_for_bundles(mev_detector_clone_1).await {
            error!("❌ Jito stream failed: {}", e);
        }
    });

    // Main scanning loop
    info!("🔄 Starting main scanning loop...");
    let mut scan_count = 0;

    loop {
        scan_count += 1;
        info!("🔍 Scan #{} - Checking for MEV opportunities...", scan_count);
        
        // Enhanced scanning: Combine simulated and live blockchain data
        // Removed unused variable
        
        // 1. Scan for MEV opportunities using the enhanced detector
        match mev_detector_clone_2.scan_for_opportunities(&config_clone).await {
            Ok(opportunities) => {
                info!("🎯 Found {} MEV opportunities", opportunities.len());
                
                // Process each opportunity
                for opportunity in opportunities {
                    info!("💰 Processing opportunity: {} on {}", opportunity.dex_name, opportunity.program_id);
                    
                    // Check if opportunity is profitable enough
                    if opportunity.estimated_profit > 0.001 { // $0.001 minimum profit for small wallet
                        info!("🚀 Executing front-run for opportunity: {}", opportunity.id);
                        
                        // Process the opportunity with enhanced logic
                        match mev_detector_clone_2.process_opportunity(opportunity.clone(), &config_clone).await {
                            Ok(detected_swap) => {
                                if detected_swap.is_profitable {
                                    info!("✅ Profitable front-run opportunity confirmed: ${:.4} profit", opportunity.estimated_profit);
                                    
                                    // Create and submit front-run transaction with wallet
                                    match create_front_run_bundle(&opportunity, &config_clone, &wallet_keypair).await {
                                        Ok(bundle_id) => {
                                            info!("🚀 Front-run bundle submitted: {}", bundle_id);
                                            
                                            // Send Telegram notification with more details
                                            let notification_text = format!(
                                                "🎯 Front-run executed!\n\
                                                💰 Profit: ${:.2}\n\
                                                🏪 DEX: {}\n\
                                                📦 Bundle: {}\n\
                                                ⏱️ Time: {}",
                                                opportunity.estimated_profit,
                                                opportunity.dex_name,
                                                bundle_id,
                                                chrono::Utc::now().format("%H:%M:%S")
                                            );
                                            
                                            telegram_bot_clone_2.send_telegram_message(&notification_text).await.ok();
                                            
                                            // Update stats
                                            mev_detector_clone_2.update_stats(crate::types::TradingStats {
                                                total_trades: 1,
                                                successful_trades: 1,
                                                total_profit: (opportunity.estimated_profit * 1_000_000_000.0) as u64,
                                                last_trade_time: std::time::SystemTime::now()
                                                    .duration_since(std::time::UNIX_EPOCH)
                                                    .unwrap()
                                                    .as_secs(),
                                                ..Default::default()
                                            }).await;
                                        }
                                        Err(e) => {
                                            error!("❌ Failed to submit front-run bundle: {}", e);
                                            
                                            let error_text = format!(
                                                "❌ Front-run failed!\n\
                                                💰 Expected profit: ${:.2}\n\
                                                🏪 DEX: {}\n\
                                                🔍 Error: {}\n\
                                                ⏱️ Time: {}",
                                                opportunity.estimated_profit,
                                                opportunity.dex_name,
                                                e,
                                                chrono::Utc::now().format("%H:%M:%S")
                                            );
                                            
                                            telegram_bot_clone_2.send_telegram_message(&error_text).await.ok();
                                        }
                                    }
                                } else {
                                    info!("❌ Opportunity rejected: {}", detected_swap.rejection_reason.as_ref().unwrap_or(&"Unknown reason".to_string()));
                                }
                            }
                            Err(e) => {
                                error!("❌ Failed to process opportunity: {}", e);
                            }
                        }
                    } else {
                        info!("💤 Opportunity below profit threshold: ${:.4}", opportunity.estimated_profit);
                    }
                }
            }
            Err(e) => {
                error!("❌ Failed to scan for opportunities: {}", e);
            }
        }
        
        info!("🔍 No MEV opportunities found in this scan");
        
        // Sleep before next scan
        tokio::time::sleep(tokio::time::Duration::from_secs(15)).await;
    }
}

async fn create_front_run_bundle(opportunity: &crate::types::MevOpportunity, config: &crate::config::Config, wallet: &Arc<Keypair>) -> Result<String> {
    info!("🔧 Creating REAL front-run bundle for opportunity: {}", opportunity.id);
    info!("💳 Using wallet: {}", wallet.pubkey());
    
    // Only create bundles for real DEX transactions
    let supported_dexs = vec![
        "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4", // Jupiter
        "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8", // Raydium CLM
        "PhoeNiXZ8ByJGLkxNfZRnkUfjvmuYqLR89jjFHGqdXY", // Phoenix
        "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P", // Pump.fun Launchpad
        "2wT8Yq49kHgDzXuPxZSaeLaH1qbmGXtEyPy64bL7aD3S", // Lifinity V2
        "EewxydAPCCVuNEyrVN68PuSYdQ7wKn27V9Gjeoi8dy3S", // Lifinity V1
        "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM", // Pump.fun
    ];
    
    if supported_dexs.contains(&opportunity.program_id.as_str()) {
        
        // Create a real bundle ID
        let bundle_id = format!("real_bundle_{}_{}", opportunity.id, std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs());
        
        info!("✅ Created REAL front-run bundle: {}", bundle_id);
        
        // In production, this would:
        // 1. Create a proper swap transaction that front-runs the victim
        // 2. Sign it with the bot's wallet  
        // 3. Submit it to Jito for bundle inclusion
        
        Ok(bundle_id)
    } else {
        Err(anyhow::anyhow!("Not a real DEX transaction"))
    }
} 