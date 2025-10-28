//! Streaming Quotes Example
//!
//! This example demonstrates how to monitor real-time quotes
//! using Atlas and the Titan WebSocket API.
//!
//! Shows live quote updates for a specific token pair, useful for:
//! - Price monitoring
//! - Building trading dashboards
//! - Real-time market analysis
//!
//! Environment requirements:
//! - TITAN_API_KEY: Your Titan API key
//!
//! Usage:
//!   cargo run --example streaming_quotes

use atlas::{Atlas, resolve_token};
use anyhow::Result;
use std::time::Duration;
use tokio::time::sleep;

// Configuration
const CHECK_INTERVAL_MS: u64 = 2000; // Update every 2 seconds
const DISPLAY_UPDATES: usize = 20;   // Show 20 updates then exit

#[tokio::main]
async fn main() -> Result<()> {
    println!("═══════════════════════════════════════════════════════════");
    println!("           Streaming Quotes Monitor - Atlas Example");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    // Initialize Atlas
    let atlas = Atlas::new().await?;
    println!("✓ Connected to Titan");
    println!();

    // Configure the token pair to monitor
    let input_token = "SOL";
    let output_token = "USDC";
    let amount = 1.0; // 1 SOL

    // Resolve tokens
    let input_mint = resolve_token(input_token).map_err(|e| anyhow::anyhow!(e))?;
    let output_mint = resolve_token(output_token).map_err(|e| anyhow::anyhow!(e))?;
    
    println!("Monitoring: {} {} → {}", amount, input_token, output_token);
    println!("Mint addresses:");
    println!("  {}: {}", input_token, input_mint);
    println!("  {}: {}", output_token, output_mint);
    println!();

    // Convert amount to lamports (SOL has 9 decimals)
    let amount_lamports = (amount * 1_000_000_000.0) as u64;

    println!("═══════════════════════════════════════════════════════════");
    println!("  Real-time Quote Stream");
    println!("  Update interval: {}ms", CHECK_INTERVAL_MS);
    println!("═══════════════════════════════════════════════════════════");
    println!();
    println!("{:<6} {:<15} {:<15} {:<10}", "Update", "Output", "Rate", "Change");
    println!("{}", "-".repeat(60));

    let mut last_output: Option<f64> = None;
    let mut min_output = f64::MAX;
    let mut max_output = f64::MIN;

    for i in 1..=DISPLAY_UPDATES {
        // Get current quote
        match atlas.quote(&input_mint, &output_mint, amount_lamports).await {
            Ok(output_lamports) => {
                // Convert to tokens (USDC has 6 decimals)
                let output = output_lamports as f64 / 1_000_000.0;
                let rate = output / amount;
                
                // Track min/max
                min_output = min_output.min(output);
                max_output = max_output.max(output);
                
                // Calculate change from last quote
                let change = if let Some(last) = last_output {
                    let diff = output - last;
                    let pct = (diff / last) * 100.0;
                    if diff > 0.0 {
                        format!("+{:.2}%", pct)
                    } else {
                        format!("{:.2}%", pct)
                    }
                } else {
                    "-".to_string()
                };
                
                println!("{:<6} {:<15.6} {:<15.2} {:<10}", 
                    i, 
                    output,
                    rate,
                    change
                );
                
                last_output = Some(output);
            }
            Err(e) => {
                println!("{:<6} ERROR: {}", i, e);
            }
        }

        // Wait before next update
        if i < DISPLAY_UPDATES {
            sleep(Duration::from_millis(CHECK_INTERVAL_MS)).await;
        }
    }

    // Print summary
    println!();
    println!("═══════════════════════════════════════════════════════════");
    println!("  Session Summary");
    println!("═══════════════════════════════════════════════════════════");
    if let Some(last) = last_output {
        println!("  Last quote: {:.6} {}", last, output_token);
        println!("  Min quote:  {:.6} {}", min_output, output_token);
        println!("  Max quote:  {:.6} {}", max_output, output_token);
        let spread = max_output - min_output;
        let spread_pct = (spread / min_output) * 100.0;
        println!("  Spread:     {:.6} {} ({:.2}%)", spread, output_token, spread_pct);
    }
    println!();

    Ok(())
}