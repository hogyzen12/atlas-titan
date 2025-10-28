//! Simple swap example
//!
//! This example demonstrates the most basic usage of Atlas:
//! swapping tokens on Titan protocol with minimal configuration.
//!
//! Environment requirements:
//! - TITAN_API_KEY: Your Titan API key
//! - Wallet with SOL balance for trading
//!
//! Usage:
//!   cargo run --example simple_swap

use atlas::{Atlas, resolve_token};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Create Atlas instance (auto-configures from environment)
    let atlas = Atlas::new().await?;
    
    println!("Atlas initialized successfully!");
    println!("Your address: {}", atlas.pubkey());
    println!();
    
    // Define swap parameters using token symbols
    let input_token = "SOL";
    let output_token = "USDC";
    let amount = 0.01; // 0.01 SOL
    
    // Resolve token symbols to mint addresses
    let input_mint = resolve_token(input_token).map_err(|e| anyhow::anyhow!(e))?;
    let output_mint = resolve_token(output_token).map_err(|e| anyhow::anyhow!(e))?;
    
    // Convert to lamports (SOL has 9 decimals)
    let amount_lamports = (amount * 1_000_000_000.0) as u64;
    
    println!("Swapping {} {} for {}...", amount, input_token, output_token);
    println!("  Input mint:  {}", input_mint);
    println!("  Output mint: {}", output_mint);
    println!("  Amount: {} lamports", amount_lamports);
    println!();
    
    // Execute the swap
    let signature = atlas.swap(&input_mint, &output_mint, amount_lamports).await?;
    
    println!("Swap successful!");
    println!("  Signature: {}", signature);
    println!("  Explorer: https://solscan.io/tx/{}", signature);
    
    Ok(())
}