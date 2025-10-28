//! Atlas CLI - Developer-friendly Titan protocol trading
//!
//! A simple command-line interface for trading on Titan protocol

use atlas::{Atlas, Config, resolve_token, list_tokens};
use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[command(name = "atlas")]
#[command(about = "Developer-friendly Titan protocol trading", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Get a quote for swapping tokens
    Quote {
        /// Input token (symbol like 'SOL' or mint address)
        input: String,

        /// Output token (symbol like 'USDC' or mint address)
        output: String,

        /// Amount in tokens (e.g., 1.0 for 1 SOL, 100 for 100 USDC)
        amount: f64,
    },

    /// Execute a swap on Titan protocol
    Swap {
        /// Input token (symbol like 'SOL' or mint address)
        input: String,

        /// Output token (symbol like 'USDC' or mint address)
        output: String,

        /// Amount in tokens (e.g., 0.1 for 0.1 SOL, 100 for 100 USDC)
        amount: f64,
        
        /// Submit transaction without waiting for confirmation
        #[arg(long)]
        no_wait: bool,
    },
    
    /// Check the status of a transaction
    Status {
        /// Transaction signature to check
        signature: String,
    },

    /// Show current configuration
    Config,

    /// Show your wallet address
    Address,
    
    /// List available token presets
    Tokens,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Parse CLI arguments
    let cli = Cli::parse();

    // Create Atlas instance
    let atlas = Atlas::new().await?;

    match cli.command {
        Commands::Quote {
            input,
            output,
            amount,
        } => {
            // Resolve token symbols to mint addresses
            let input_mint = resolve_token(&input)?;
            let output_mint = resolve_token(&output)?;
            
            // Get decimals for input token
            let input_decimals = atlas::get_token_decimals(&input)?;
            let amount_lamports = (amount * 10_f64.powi(input_decimals as i32)) as u64;
            
            println!("Getting quote for swap...");
            println!("  Input: {} {}", amount, input);
            println!("  Output: {}", output);
            println!();

            let output_lamports = atlas.quote(&input_mint, &output_mint, amount_lamports).await?;
            
            // Get decimals for output token
            let output_decimals = atlas::get_token_decimals(&output)?;
            let output_amount = output_lamports as f64 / 10_f64.powi(output_decimals as i32);

            println!("Quote received:");
            println!("  Expected output: {} {}", output_amount, output);
            println!("  Rate: {} {} per {}", output_amount / amount, output, input);
        }

        Commands::Swap {
            input,
            output,
            amount,
            no_wait,
        } => {
            // Resolve token symbols to mint addresses
            let input_mint = resolve_token(&input)?;
            let output_mint = resolve_token(&output)?;
            
            // Get decimals for input token
            let input_decimals = atlas::get_token_decimals(&input)?;
            let amount_lamports = (amount * 10_f64.powi(input_decimals as i32)) as u64;
            
            println!("Executing swap...");
            println!("  Input: {} {}", amount, input);
            println!("  Output: {}", output);
            println!();

            let signature = atlas.swap_with_options(&input_mint, &output_mint, amount_lamports, !no_wait).await?;

            if !no_wait {
                println!("Swap successful!");
                println!("  Signature: {}", signature);
                println!("  Explorer: https://solscan.io/tx/{}", signature);
            }
        }
        
        Commands::Status { signature } => {
            println!("Checking transaction status...");
            println!("  Signature: {}", signature);
            println!();
            
            let status = atlas.check_transaction_status(&signature).await?;
            
            println!("Transaction status: {}", status);
            println!("Explorer: https://solscan.io/tx/{}", signature);
        }

        Commands::Config => {
            let config = Config::from_env()?;
            
            println!("Atlas Configuration:");
            println!();
            println!("  RPC URL: {}", config.rpc_url);
            println!("  Keypair path: {}", config.keypair_path);
            println!("  Jito tip: {} lamports ({} SOL)", 
                config.jito_tip_lamports,
                config.jito_tip_lamports as f64 / 1_000_000_000.0
            );
            
            if let Some(api_key) = &config.titan_api_key {
                println!("  Titan API key: {}...{}", 
                    &api_key[..8.min(api_key.len())],
                    if api_key.len() > 8 { "****" } else { "" }
                );
            } else {
                println!("  Titan API key: Not set");
            }
            
            println!("  Titan endpoint: {}", config.titan_ws_endpoint);
            println!();
            println!("Environment variables:");
            println!("  TITAN_API_KEY - Titan API key (required for trading)");
            println!("  RPC_URL or SOLANA_RPC_URL - Solana RPC endpoint");
            println!("  SOLANA_KEYPAIR or KEYPAIR_PATH - Path to keypair file");
            println!("  JITO_TIP_LAMPORTS - Jito tip amount (default: 100000)");
        }

        Commands::Address => {
            let pubkey = atlas.pubkey();
            println!("Your wallet address: {}", pubkey);
            println!();
            println!("Explorer: https://solscan.io/address/{}", pubkey);
        }
        
        Commands::Tokens => {
            println!("Available Token Presets:");
            println!();
            println!("{:<8} {:<30} {:<10} {}", "SYMBOL", "NAME", "DECIMALS", "MINT ADDRESS");
            println!("{}", "-".repeat(100));
            
            for token in list_tokens() {
                println!("{:<8} {:<30} {:<10} {}", 
                    token.symbol, 
                    token.name, 
                    token.decimals,
                    token.mint
                );
            }
            
            println!();
            println!("Usage: atlas swap -i SOL -o USDC -a 1000000000");
            println!("   Or: atlas swap -i <full_mint_address> -o <full_mint_address> -a <amount>");
        }
    }

    Ok(())
}