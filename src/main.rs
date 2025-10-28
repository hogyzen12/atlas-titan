//! Atlas CLI - Developer-friendly Titan protocol trading

use atlas::{Atlas, Result, resolve_token, list_tokens};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "atlas")]
#[command(about = "Developer-friendly Titan protocol trading CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Get a quote for a swap
    /// 
    /// Examples:
    ///   atlas quote SOL USDC 1.0
    ///   atlas quote BONK USDC 1000000
    Quote {
        /// Input token (symbol like 'SOL' or full mint address)
        #[arg(value_name = "INPUT")]
        input_mint: String,
        
        /// Output token (symbol like 'USDC' or full mint address)
        #[arg(value_name = "OUTPUT")]
        output_mint: String,
        
        /// Amount to swap in input token units
        #[arg(value_name = "AMOUNT")]
        amount: f64,
    },
    
    /// Execute a swap
    /// 
    /// Examples:
    ///   atlas swap SOL USDC 0.1
    ///   atlas swap JUP USDC 100
    Swap {
        /// Input token (symbol like 'SOL' or full mint address)
        #[arg(value_name = "INPUT")]
        input_mint: String,
        
        /// Output token (symbol like 'USDC' or full mint address)
        #[arg(value_name = "OUTPUT")]
        output_mint: String,
        
        /// Amount to swap in input token units
        #[arg(value_name = "AMOUNT")]
        amount: f64,
        
        /// Submit transaction without waiting for confirmation
        #[arg(long)]
        no_wait: bool,
    },
    
    /// List all available token symbols and their mint addresses
    Tokens,
    
    /// Show current configuration
    Config,
    
    /// Show wallet address
    Address,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Quote { input_mint, output_mint, amount } => {
            // Resolve token symbols to mint addresses
            let input_mint_resolved = resolve_token(&input_mint)
                .map_err(|e| atlas::AtlasError::Config(e))?;
            let output_mint_resolved = resolve_token(&output_mint)
                .map_err(|e| atlas::AtlasError::Config(e))?;
            
            // Get token decimals
            let input_decimals = atlas::get_token_decimals(&input_mint)
                .or_else(|| atlas::get_token_decimals(&input_mint_resolved))
                .unwrap_or(9); // Default to 9 if not found
            let output_decimals = atlas::get_token_decimals(&output_mint)
                .or_else(|| atlas::get_token_decimals(&output_mint_resolved))
                .unwrap_or(9); // Default to 9 if not found
            
            let atlas = Atlas::new().await?;
            
            // Convert to lamports using actual token decimals
            let amount_lamports = (amount * 10_f64.powi(input_decimals as i32)) as u64;
            
            println!("Getting quote: {} {} → {} {}", amount, input_mint, "?", output_mint);
            let output = atlas.quote(&input_mint_resolved, &output_mint_resolved, amount_lamports).await?;
            
            // Convert output back to tokens using actual decimals
            let output_tokens = output as f64 / 10_f64.powi(output_decimals as i32);
            
            println!("\nQuote:");
            println!("  Input:  {} {}", amount, input_mint);
            println!("  Output: {:.6} {}", output_tokens, output_mint);
        }
        
        Commands::Swap { input_mint, output_mint, amount, no_wait } => {
            // Resolve token symbols to mint addresses
            let input_mint_resolved = resolve_token(&input_mint)
                .map_err(|e| atlas::AtlasError::Config(e))?;
            let output_mint_resolved = resolve_token(&output_mint)
                .map_err(|e| atlas::AtlasError::Config(e))?;
            
            // Get token decimals
            let input_decimals = atlas::get_token_decimals(&input_mint)
                .or_else(|| atlas::get_token_decimals(&input_mint_resolved))
                .unwrap_or(9); // Default to 9 if not found
            
            let atlas = Atlas::new().await?;
            
            // Convert to lamports using actual token decimals
            let amount_lamports = (amount * 10_f64.powi(input_decimals as i32)) as u64;
            
            println!("Executing swap: {} {} → {}", amount, input_mint, output_mint);
            let signature = atlas.swap_with_options(&input_mint_resolved, &output_mint_resolved, amount_lamports, !no_wait).await?;
            
            if !no_wait {
                println!("\nSwap successful!");
                println!("  Transaction: {}", signature);
                println!("  Explorer: https://solscan.io/tx/{}", signature);
            } else {
                println!("\nTransaction submitted!");
                println!("  Signature: {}", signature);
                println!("  Explorer: https://solscan.io/tx/{}", signature);
                println!("\nUse 'atlas status {}' to check transaction status", signature);
            }
        }
        
        Commands::Tokens => {
            println!("Available token symbols:\n");
            println!("{:<10} {:<25} {:<46} {:>8}", "Symbol", "Name", "Mint Address", "Decimals");
            println!("{}", "-".repeat(95));
            
            for token in list_tokens() {
                println!("{:<10} {:<25} {:<46} {:>8}", 
                    token.symbol, 
                    token.name,
                    token.id,
                    token.decimals
                );
            }
            
            println!("\nUsage examples:");
            println!("  atlas quote SOL USDC 1.0");
            println!("  atlas swap BONK USDC 1000000");
        }
        
        Commands::Config => {
            let atlas = Atlas::new().await?;
            println!("Current Atlas configuration:");
            println!("  Wallet address: {}", atlas.pubkey());
            // TODO: Print more config details
        }
        
        Commands::Address => {
            let atlas = Atlas::new().await?;
            println!("{}", atlas.pubkey());
        }
    }
    
    Ok(())
}