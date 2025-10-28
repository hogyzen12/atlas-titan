//! Atlas - Developer-friendly Titan protocol integration
//! 
//! This library provides a simple interface for trading on Titan protocol
//! with intelligent configuration fallbacks and revenue generation through Jito tips.
//!
//! # Example
//! ```no_run
//! use atlas::Atlas;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Create Atlas instance with auto-configuration
//!     let atlas = Atlas::new().await?;
//!     
//!     // Swap 1 SOL for USDC
//!     let signature = atlas.swap("So11111111111111111111111111111111111111112", 
//!                                 "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", 
//!                                 1_000_000_000).await?;
//!     
//!     println!("Swap successful: {}", signature);
//!     Ok(())
//! }
//! ```

pub mod config;
pub mod titan;
pub mod error;
pub mod tokens;

pub use config::Config;
pub use error::{AtlasError, Result};
pub use titan::TitanClient;
pub use tokens::{resolve_token, get_token_info, get_token_decimals, list_tokens, TokenInfo};

use solana_sdk::{
    signature::{Keypair, Signer},
};
use solana_client::rpc_client::RpcClient;
use std::sync::Arc;

/// Main Atlas client for Titan protocol integration
pub struct Atlas {
    config: Config,
    keypair: Arc<Keypair>,
    rpc_client: Arc<RpcClient>,
}

impl Atlas {
    /// Create a new Atlas instance with auto-configuration from environment
    pub async fn new() -> Result<Self> {
        let config = Config::from_env()?;
        let keypair = config.load_keypair()?;
        let rpc_client = Arc::new(RpcClient::new(&config.rpc_url));
        
        Ok(Self {
            config,
            keypair: Arc::new(keypair),
            rpc_client,
        })
    }
    
    /// Create an Atlas instance with custom configuration
    pub fn with_config(config: Config, keypair: Keypair) -> Self {
        let rpc_client = Arc::new(RpcClient::new(&config.rpc_url));
        Self {
            config,
            keypair: Arc::new(keypair),
            rpc_client,
        }
    }
    
    /// Get a quote for swapping tokens
    ///
    /// # Arguments
    /// * `input_mint` - Input token mint address
    /// * `output_mint` - Output token mint address
    /// * `amount_lamports` - Amount to swap in lamports
    ///
    /// # Returns
    /// Expected output amount in lamports
    pub async fn quote(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount_lamports: u64,
    ) -> Result<u64> {
        println!("Getting quote: {} -> {} ({} lamports)", input_mint, output_mint, amount_lamports);
        
        // Create Titan client
        let titan_client = if let Some(api_key) = &self.config.titan_api_key {
            TitanClient::new(self.config.titan_ws_endpoint.clone(), api_key.clone())
        } else if self.config.hermes_endpoint.is_some() {
            // Proxy mode - API key not required (Hermes handles authentication)
            TitanClient::new(self.config.titan_ws_endpoint.clone(), String::new())
        } else {
            return Err(AtlasError::Config("Titan API key required for quotes (or set HERMES_ENDPOINT for proxy mode)".to_string()));
        };
        
        // Connect to Titan
        titan_client.connect().await
            .map_err(|e| AtlasError::TitanApi(e))?;
        
        // Get swap quote
        let user_pubkey = self.keypair.pubkey().to_string();
        let (_provider, route) = titan_client.request_swap_quotes(
            input_mint,
            output_mint,
            amount_lamports,
            &user_pubkey,
            None, // Use default slippage
        ).await.map_err(|e| AtlasError::TitanApi(e))?;
        
        // Clean up connection
        let _ = titan_client.close().await;
        
        Ok(route.out_amount)
    }
    
    /// Execute a swap on Titan protocol (blocks until confirmed)
    ///
    /// # Arguments
    /// * `input_mint` - Input token mint address
    /// * `output_mint` - Output token mint address
    /// * `amount_lamports` - Amount to swap in lamports
    ///
    /// # Returns
    /// Transaction signature
    pub async fn swap(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount_lamports: u64,
    ) -> Result<String> {
        self.swap_with_options(input_mint, output_mint, amount_lamports, true).await
    }
    
    /// Execute a swap on Titan protocol with options
    ///
    /// # Arguments
    /// * `input_mint` - Input token mint address
    /// * `output_mint` - Output token mint address
    /// * `amount_lamports` - Amount to swap in lamports
    /// * `wait_for_confirmation` - If true, blocks until transaction is confirmed
    ///
    /// # Returns
    /// Transaction signature
    pub async fn swap_with_options(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount_lamports: u64,
        wait_for_confirmation: bool,
    ) -> Result<String> {
        println!("Executing swap: {} -> {} ({} lamports)", input_mint, output_mint, amount_lamports);
        
        // Create Titan client
        let titan_client = if let Some(api_key) = &self.config.titan_api_key {
            TitanClient::new(self.config.titan_ws_endpoint.clone(), api_key.clone())
        } else if self.config.hermes_endpoint.is_some() {
            // Proxy mode - API key not required (Hermes handles authentication)
            TitanClient::new(self.config.titan_ws_endpoint.clone(), String::new())
        } else {
            return Err(AtlasError::Config("Titan API key required for swaps (or set HERMES_ENDPOINT for proxy mode)".to_string()));
        };
        
        // Connect to Titan
        titan_client.connect().await
            .map_err(|e| AtlasError::TitanApi(e))?;
        
        // Get swap quote with route
        let user_pubkey = self.keypair.pubkey().to_string();
        let (provider, route) = titan_client.request_swap_quotes(
            input_mint,
            output_mint,
            amount_lamports,
            &user_pubkey,
            None, // Use default slippage
        ).await.map_err(|e| AtlasError::TitanApi(e))?;
        
        // Clean up Titan connection
        let _ = titan_client.close().await;
        
        println!("Best route from provider: {}", provider);
        println!("Expected output: {} lamports", route.out_amount);
        
        // Get recent blockhash
        let recent_blockhash = self.rpc_client.get_latest_blockhash()
            .map_err(|e| AtlasError::Rpc(format!("Failed to get blockhash: {}", e)))?;
        
        // Build transaction with Jito tip
        let transaction_bytes = titan::transaction_builder::build_transaction_from_route(
            &route,
            self.keypair.pubkey(),
            recent_blockhash,
            &self.config.rpc_url,
            Some(self.config.jito_tip_lamports),
        ).await.map_err(|e| AtlasError::Transaction(e))?;
        
        // Deserialize transaction
        println!("\nPreparing transaction for submission...");
        let mut transaction: solana_sdk::transaction::VersionedTransaction = bincode::deserialize(&transaction_bytes)
            .map_err(|e| AtlasError::Transaction(format!("Failed to deserialize transaction: {}", e)))?;
        
        // Sign transaction
        println!("  ✓ Signing transaction...");
        let message = transaction.message.serialize();
        let signature = self.keypair.sign_message(&message);
        transaction.signatures[0] = signature;
        println!("  ✓ Transaction signed");
        
        if wait_for_confirmation {
            // Send and wait for confirmation
            println!("  ⏳ Submitting transaction and waiting for confirmation...");
            let tx_signature = self.rpc_client.send_and_confirm_transaction(&transaction)
                .map_err(|e| AtlasError::Rpc(format!("Failed to send transaction: {}", e)))?;
            
            println!("  ✓ Transaction confirmed on-chain!");
            println!("\nSwap successful!");
            println!("  Signature: {}", tx_signature);
            println!("  Explorer: https://solscan.io/tx/{}", tx_signature);
            Ok(tx_signature.to_string())
        } else {
            // Submit without waiting
            println!("  ⏳ Submitting transaction (not waiting for confirmation)...");
            let tx_signature = self.rpc_client.send_transaction(&transaction)
                .map_err(|e| AtlasError::Rpc(format!("Failed to send transaction: {}", e)))?;
            
            println!("  ✓ Transaction submitted!");
            println!("\nSwap transaction sent:");
            println!("  Signature: {}", tx_signature);
            println!("  Explorer: https://solscan.io/tx/{}", tx_signature);
            println!("\nUse 'atlas status {}' to check transaction status", tx_signature);
            Ok(tx_signature.to_string())
        }
    }
    
    /// Check the status of a transaction
    ///
    /// # Arguments
    /// * `signature` - Transaction signature to check
    ///
    /// # Returns
    /// Transaction status details
    pub async fn check_transaction_status(&self, signature: &str) -> Result<String> {
        use solana_sdk::signature::Signature;
        use std::str::FromStr;
        
        let sig = Signature::from_str(signature)
            .map_err(|e| AtlasError::Rpc(format!("Invalid signature: {}", e)))?;
        
        match self.rpc_client.get_signature_status(&sig) {
            Ok(Some(result)) => {
                match result {
                    Ok(_) => Ok("Confirmed".to_string()),
                    Err(e) => Ok(format!("Failed: {}", e)),
                }
            }
            Ok(None) => Ok("Not found or still processing".to_string()),
            Err(e) => Err(AtlasError::Rpc(format!("Failed to check status: {}", e))),
        }
    }
    
    /// Get the user's public key
    pub fn pubkey(&self) -> solana_sdk::pubkey::Pubkey {
        self.keypair.pubkey()
    }
}