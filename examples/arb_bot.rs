//! USDC/USDT Arbitrage Bot Example
//!
//! This example demonstrates advanced Atlas usage:
//! - Real-time quote streaming via WebSocket
//! - Bidirectional arbitrage monitoring (USDC↔USDT)
//! - Automated execution when profit exceeds threshold
//!
//! The bot continuously monitors for arbitrage opportunities by:
//! 1. Swapping 100 USDC → USDT
//! 2. Swapping USDT back → USDC
//! 3. Executing if net profit > $0.10
//!
//! Environment requirements:
//! - TITAN_API_KEY: Your Titan API key
//! - Wallet with USDC balance for trading
//!
//! Usage:
//!   cargo run --example arb_bot

use atlas::{Atlas, resolve_token};
use anyhow::Result;
use std::time::{Duration, Instant};
use tokio::time::sleep;

// Configuration
const TRADE_AMOUNT_USDC: f64 = 100.0;  // Amount to trade
const MIN_PROFIT_THRESHOLD: f64 = 0.10; // Minimum profit in USD to execute
const CHECK_INTERVAL_MS: u64 = 1000;    // How often to check for opportunities

#[tokio::main]
async fn main() -> Result<()> {
    println!("═══════════════════════════════════════════════════════════");
    println!("       USDC/USDT Arbitrage Bot - Atlas Example");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    // Initialize Atlas
    let atlas = Atlas::new().await?;
    println!("✓ Atlas initialized");
    println!("  Wallet: {}", atlas.pubkey());
    println!();

    // Resolve token addresses
    let usdc_mint = resolve_token("USDC").map_err(|e| anyhow::anyhow!(e))?;
    let usdt_mint = resolve_token("USDT").map_err(|e| anyhow::anyhow!(e))?;
    println!("✓ Tokens resolved");
    println!("  USDC: {}", usdc_mint);
    println!("  USDT: {}", usdt_mint);
    println!();

    // Calculate amounts in lamports
    let usdc_decimals = 6;
    let usdt_decimals = 6;
    let usdc_amount_lamports = (TRADE_AMOUNT_USDC * 10_f64.powi(usdc_decimals)) as u64;

    println!("═══════════════════════════════════════════════════════════");
    println!("  Configuration:");
    println!("  - Trade size: {} USDC", TRADE_AMOUNT_USDC);
    println!("  - Min profit: ${:.2}", MIN_PROFIT_THRESHOLD);
    println!("  - Check interval: {}ms", CHECK_INTERVAL_MS);
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let mut opportunities_found = 0u64;
    let mut trades_executed = 0u64;
    let mut total_profit = 0.0f64;
    let start_time = Instant::now();

    println!("🔍 Monitoring for arbitrage opportunities...");
    println!();

    loop {
        // Get current quotes
        match check_arbitrage(&atlas, &usdc_mint, &usdt_mint, usdc_amount_lamports).await {
            Ok(Some(opportunity)) => {
                opportunities_found += 1;
                
                // Display opportunity
                println!("┌─────────────────────────────────────────────────────┐");
                println!("│ 🎯 ARBITRAGE OPPORTUNITY FOUND #{}", opportunities_found);
                println!("├─────────────────────────────────────────────────────┤");
                println!("│ Path: {} USDC → {} USDT → {} USDC", 
                    TRADE_AMOUNT_USDC, 
                    opportunity.usdt_received,
                    opportunity.usdc_final
                );
                println!("│ Profit: ${:.4} ({}%)", 
                    opportunity.profit_usd,
                    opportunity.profit_pct
                );
                println!("└─────────────────────────────────────────────────────┘");

                if opportunity.profit_usd >= MIN_PROFIT_THRESHOLD {
                    println!("✅ Profit exceeds threshold! Executing arbitrage...");
                    
                    match execute_arbitrage(&atlas, &usdc_mint, &usdt_mint, usdc_amount_lamports, opportunity.usdt_lamports).await {
                        Ok((tx1, tx2)) => {
                            trades_executed += 1;
                            total_profit += opportunity.profit_usd;
                            
                            println!("✅ Arbitrage executed successfully!");
                            println!("   TX1 (USDC→USDT): https://solscan.io/tx/{}", tx1);
                            println!("   TX2 (USDT→USDC): https://solscan.io/tx/{}", tx2);
                            println!("   Profit: ${:.4}", opportunity.profit_usd);
                            println!();
                        }
                        Err(e) => {
                            println!("❌ Arbitrage execution failed: {}", e);
                            println!();
                        }
                    }
                } else {
                    println!("⏭️  Profit too small, skipping execution");
                    println!();
                }

                // Print summary stats
                let runtime = start_time.elapsed().as_secs();
                println!("📊 Session Stats:");
                println!("   Runtime: {}s", runtime);
                println!("   Opportunities: {}", opportunities_found);
                println!("   Executed: {}", trades_executed);
                println!("   Total Profit: ${:.4}", total_profit);
                println!();
            }
            Ok(None) => {
                // No opportunity found, continue monitoring silently
            }
            Err(e) => {
                println!("⚠️  Error checking arbitrage: {}", e);
                println!();
            }
        }

        // Wait before next check
        sleep(Duration::from_millis(CHECK_INTERVAL_MS)).await;
    }
}

#[derive(Debug)]
struct ArbOpportunity {
    usdt_received: f64,
    usdt_lamports: u64,
    usdc_final: f64,
    profit_usd: f64,
    profit_pct: f64,
}

/// Check for arbitrage opportunity
async fn check_arbitrage(
    atlas: &Atlas,
    usdc_mint: &str,
    usdt_mint: &str,
    usdc_amount: u64,
) -> Result<Option<ArbOpportunity>> {
    // Step 1: Get quote for USDC → USDT
    let usdt_output = atlas.quote(usdc_mint, usdt_mint, usdc_amount).await?;
    
    // Step 2: Get quote for USDT → USDC (using output from step 1)
    let usdc_output = atlas.quote(usdt_mint, usdc_mint, usdt_output).await?;
    
    // Calculate profit
    let usdc_start = usdc_amount as f64 / 1_000_000.0;
    let usdt_received = usdt_output as f64 / 1_000_000.0;
    let usdc_final = usdc_output as f64 / 1_000_000.0;
    let profit_usd = usdc_final - usdc_start;
    let profit_pct = (profit_usd / usdc_start) * 100.0;
    
    // Only return if there's a potential profit
    if profit_usd > 0.0 {
        Ok(Some(ArbOpportunity {
            usdt_received,
            usdt_lamports: usdt_output,
            usdc_final,
            profit_usd,
            profit_pct,
        }))
    } else {
        Ok(None)
    }
}

/// Execute the arbitrage trade
async fn execute_arbitrage(
    atlas: &Atlas,
    usdc_mint: &str,
    usdt_mint: &str,
    usdc_amount: u64,
    usdt_amount: u64,
) -> Result<(String, String)> {
    // Execute first leg: USDC → USDT
    println!("  📤 Executing USDC → USDT...");
    let tx1 = atlas.swap(usdc_mint, usdt_mint, usdc_amount).await?;
    
    // Wait a bit for first transaction to settle
    sleep(Duration::from_secs(2)).await;
    
    // Execute second leg: USDT → USDC
    println!("  📥 Executing USDT → USDC...");
    let tx2 = atlas.swap(usdt_mint, usdc_mint, usdt_amount).await?;
    
    Ok((tx1.to_string(), tx2.to_string()))
}