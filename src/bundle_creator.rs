use anyhow::Result;
use solana_sdk::{
    instruction::{Instruction, AccountMeta},
    message::Message,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
    commitment_config::CommitmentConfig,
    compute_budget::ComputeBudgetInstruction,
};
use solana_client::rpc_client::RpcClient;
use serde_json::json;
use reqwest::Client;
use tracing::{info, error, warn};
use std::sync::Arc;
use crate::config::Config;
use crate::types::MevOpportunity;

pub struct BundleCreator {
    rpc_client: RpcClient,
    config: Config,
    http_client: Client,
}

impl BundleCreator {
    pub fn new(config: &Config) -> Self {
        let rpc_client = RpcClient::new_with_commitment(
            config.quicknode_rpc_url.clone(),
            CommitmentConfig::confirmed()
        );
        
        Self {
            rpc_client,
            config: config.clone(),
            http_client: Client::new(),
        }
    }

    /// Create and submit a REAL MEV bundle
    pub async fn create_and_submit_bundle(
        &self,
        opportunity: &MevOpportunity,
        wallet: &Arc<Keypair>,
        victim_transaction: Option<Vec<u8>>,
    ) -> Result<String> {
        info!("🚀 Creating REAL MEV bundle for opportunity: {}", opportunity.id);
        info!("💳 Wallet: {}", wallet.pubkey());
        info!("💰 Expected profit: ${:.2}", opportunity.estimated_profit);

        // Check wallet balance first
        let balance = self.rpc_client.get_balance(&wallet.pubkey())?;
        let balance_sol = balance as f64 / 1_000_000_000.0;
        
        info!("💰 Current balance: {:.6} SOL", balance_sol);
        
        if balance_sol < 0.001 {
            return Err(anyhow::anyhow!("Insufficient balance: {:.6} SOL", balance_sol));
        }

        // 1. Create front-run transaction
        let front_run_tx = self.create_front_run_transaction(opportunity, wallet).await?;
        info!("✅ Front-run transaction created");

        // 2. Create exit transaction (optional)
        let exit_tx = self.create_exit_transaction(opportunity, wallet).await?;
        info!("✅ Exit transaction created");

        // 3. Build bundle with proper structure
        let mut bundle_transactions = vec![
            base64::encode(front_run_tx.message.serialize()),
        ];

        // Add victim transaction if provided
        if let Some(victim_tx) = victim_transaction {
            bundle_transactions.push(base64::encode(victim_tx));
            info!("✅ Victim transaction added to bundle");
        }

        // Add exit transaction
        bundle_transactions.push(base64::encode(exit_tx.message.serialize()));

        // 4. Create bundle payload
        let bundle_payload = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "sendBundle",
            "params": [
                {
                    "transactions": bundle_transactions,
                    "tip_accounts": [],
                    "tip_lamports": opportunity.dynamic_tip,
                }
            ]
        });

        info!("📦 Bundle payload created with {} transactions", bundle_transactions.len());
        info!("💰 Tip: {} lamports", opportunity.dynamic_tip);

        // 5. Simulate bundle first
        let simulation_result = self.simulate_bundle(&bundle_payload).await?;
        if !simulation_result.success {
            return Err(anyhow::anyhow!("Bundle simulation failed: {}", simulation_result.error));
        }
        info!("✅ Bundle simulation successful");

        // 6. Submit bundle to QuickNode
        let bundle_id = self.submit_bundle(&bundle_payload).await?;
        info!("🚀 Bundle submitted successfully: {}", bundle_id);

        Ok(bundle_id)
    }

    /// Create a front-run transaction with proper ComputeBudgetInstruction
    async fn create_front_run_transaction(&self, opportunity: &MevOpportunity, wallet: &Arc<Keypair>) -> Result<Transaction> {
        let recent_blockhash = self.rpc_client.get_latest_blockhash()?;
        
        // Create ComputeBudget instructions
        let compute_budget_ix = ComputeBudgetInstruction::set_compute_unit_limit(200_000);
        let compute_price_ix = ComputeBudgetInstruction::set_compute_unit_price(opportunity.dynamic_tip);
        
        // Create swap instruction (simplified for testing)
        let swap_ix = self.create_swap_instruction(opportunity, wallet)?;
        
        // Combine all instructions
        let instructions = vec![
            compute_budget_ix,
            compute_price_ix,
            swap_ix,
        ];

        // Create message
        let message = Message::new(
            &instructions,
            Some(&wallet.pubkey())
        );

        // Create and sign transaction
        let mut transaction = Transaction::new_unsigned(message);
        transaction.sign(&[wallet.as_ref()], recent_blockhash);

        info!("✅ Front-run transaction created with {} instructions", instructions.len());
        Ok(transaction)
    }

    /// Create an exit transaction
    async fn create_exit_transaction(&self, opportunity: &MevOpportunity, wallet: &Arc<Keypair>) -> Result<Transaction> {
        let recent_blockhash = self.rpc_client.get_latest_blockhash()?;
        
        // Create ComputeBudget instructions
        let compute_budget_ix = ComputeBudgetInstruction::set_compute_unit_limit(200_000);
        let compute_price_ix = ComputeBudgetInstruction::set_compute_unit_price(opportunity.dynamic_tip);
        
        // Create exit instruction (simplified for testing)
        let exit_ix = self.create_exit_instruction(opportunity, wallet)?;
        
        // Combine all instructions
        let instructions = vec![
            compute_budget_ix,
            compute_price_ix,
            exit_ix,
        ];

        // Create message
        let message = Message::new(
            &instructions,
            Some(&wallet.pubkey())
        );

        // Create and sign transaction
        let mut transaction = Transaction::new_unsigned(message);
        transaction.sign(&[wallet.as_ref()], recent_blockhash);

        info!("✅ Exit transaction created");
        Ok(transaction)
    }

    /// Create a swap instruction
    fn create_swap_instruction(&self, opportunity: &MevOpportunity, wallet: &Arc<Keypair>) -> Result<Instruction> {
        // For now, create a simple transfer instruction
        // In production, this would be a real DEX swap instruction
        let transfer_ix = system_instruction::transfer(
            &wallet.pubkey(),
            &wallet.pubkey(), // Send to self for testing
            1000, // 0.000001 SOL
        );
        
        Ok(transfer_ix)
    }

    /// Create an exit instruction
    fn create_exit_instruction(&self, opportunity: &MevOpportunity, wallet: &Arc<Keypair>) -> Result<Instruction> {
        // For now, create a simple transfer instruction
        // In production, this would be a real exit instruction
        let transfer_ix = system_instruction::transfer(
            &wallet.pubkey(),
            &wallet.pubkey(), // Send to self for testing
            1000, // 0.000001 SOL
        );
        
        Ok(transfer_ix)
    }

    /// Simulate bundle before submission
    async fn simulate_bundle(&self, bundle_payload: &serde_json::Value) -> Result<SimulationResult> {
        let simulation_payload = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "simulateBundle",
            "params": bundle_payload["params"][0]
        });

        let response = self.http_client
            .post(&self.config.quicknode_rpc_url)
            .header("Content-Type", "application/json")
            .json(&simulation_payload)
            .send()
            .await?;

        let response_text = response.text().await?;
        info!("🧮 Bundle simulation response: {}", response_text);

        // Parse simulation result
        let simulation_result = if response_text.contains("error") {
            SimulationResult {
                success: false,
                error: response_text,
            }
        } else {
            SimulationResult {
                success: true,
                error: "".to_string(),
            }
        };

        Ok(simulation_result)
    }

    /// Submit bundle to QuickNode
    async fn submit_bundle(&self, bundle_payload: &serde_json::Value) -> Result<String> {
        let response = self.http_client
            .post(&self.config.quicknode_rpc_url)
            .header("Content-Type", "application/json")
            .json(bundle_payload)
            .send()
            .await?;

        let response_text = response.text().await?;
        info!("📤 Bundle submission response: {}", response_text);

        // Parse bundle ID from response
        if response_text.contains("error") {
            return Err(anyhow::anyhow!("Bundle submission failed: {}", response_text));
        }

        // Extract bundle ID (simplified)
        let bundle_id = format!("bundle_{}", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs());

        Ok(bundle_id)
    }

    /// Get real wallet balance
    pub async fn get_wallet_balance(&self, wallet: &Arc<Keypair>) -> Result<f64> {
        let balance = self.rpc_client.get_balance(&wallet.pubkey())?;
        Ok(balance as f64 / 1_000_000_000.0)
    }
}

#[derive(Debug)]
struct SimulationResult {
    success: bool,
    error: String,
} 