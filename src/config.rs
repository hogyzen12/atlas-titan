//! Configuration management with intelligent environment variable fallbacks

use crate::error::{AtlasError, Result};
use solana_sdk::signature::Keypair;
use std::path::PathBuf;
use serde::Deserialize;

/// Solana CLI config file structure
#[derive(Debug, Deserialize)]
struct SolanaCliConfig {
    #[serde(rename = "json_rpc_url")]
    rpc_url: Option<String>,
    #[serde(rename = "keypair_path")]
    keypair_path: Option<String>,
}

/// Read Solana CLI config file
fn read_solana_cli_config() -> Option<SolanaCliConfig> {
    let home = std::env::var("HOME").ok()?;
    let config_path = PathBuf::from(home).join(".config/solana/cli/config.yml");
    
    let config_str = std::fs::read_to_string(&config_path).ok()?;
    serde_yaml::from_str(&config_str).ok()
}

/// Atlas configuration
#[derive(Debug, Clone)]
pub struct Config {
    /// Titan API key (optional - not required when using Hermes proxy)
    pub titan_api_key: Option<String>,
    
    /// Titan WebSocket endpoint
    pub titan_ws_endpoint: String,
    
    /// Solana RPC URL
    pub rpc_url: String,
    
    /// Hermes proxy endpoint (optional - enables proxy mode when set)
    pub hermes_endpoint: Option<String>,
    
    /// Keypair path (optional - will use Solana CLI default if not provided)
    pub keypair_path: Option<PathBuf>,
    
    /// Jito tip amount in lamports (default: 100_000 = 0.0001 SOL)
    pub jito_tip_lamports: u64,
    
    /// Jito tip account
    pub jito_tip_account: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            titan_api_key: None,
            titan_ws_endpoint: "partners.api.titan.exchange".to_string(),
            rpc_url: "https://api.mainnet-beta.solana.com".to_string(),
            hermes_endpoint: None,
            keypair_path: None,
            jito_tip_lamports: 100_000, // 0.0001 SOL
            jito_tip_account: "juLesoSmdTcRtzjCzYzRoHrnF8GhVu6KCV7uxq7nJGp".to_string(),
        }
    }
}

impl Config {
    /// Create configuration from environment variables with intelligent fallbacks
    pub fn from_env() -> Result<Self> {
        let mut config = Self::default();
        
        // Try to read Solana CLI config first
        let solana_cli_config = read_solana_cli_config();
        
        // Check if user has provided their own credentials for direct mode
        let has_titan_key = std::env::var("TITAN_API_KEY").is_ok();
        let has_rpc_url = std::env::var("RPC_URL").is_ok() || std::env::var("SOLANA_RPC_URL").is_ok();
        
        // Determine mode: direct (user credentials) or proxy (seamless default)
        if has_titan_key && has_rpc_url {
            // Direct mode - user has provided their own keys
            let api_key = std::env::var("TITAN_API_KEY").unwrap();
            config.titan_api_key = Some(api_key);
            println!("Using direct mode with your Titan API key");
            
            // Get RPC URL
            if let Ok(rpc_url) = std::env::var("RPC_URL") {
                config.rpc_url = rpc_url;
                println!("  RPC: {}", config.rpc_url);
            } else if let Ok(rpc_url) = std::env::var("SOLANA_RPC_URL") {
                config.rpc_url = rpc_url;
                println!("  RPC: {}", config.rpc_url);
            }
        } else {
            // Proxy mode - seamless default experience
            let hermes_endpoint = std::env::var("HERMES_ENDPOINT")
                .unwrap_or_else(|_| "https://hermes-titan-proxy.fly.dev".to_string());
            
            config.hermes_endpoint = Some(hermes_endpoint.clone());
            config.rpc_url = format!("{}/rpc", hermes_endpoint);
            config.titan_ws_endpoint = format!("{}/ws", hermes_endpoint);
            
            println!("Using Hermes proxy mode (no API keys needed!)");
            println!("  Endpoint: {}", hermes_endpoint);
            println!("  Tip: Set TITAN_API_KEY + RPC_URL for direct mode");
        }
        
        // Check for keypair path (environment variables take precedence over CLI config)
        if let Ok(keypair_path) = std::env::var("SOLANA_KEYPAIR") {
            config.keypair_path = Some(PathBuf::from(keypair_path));
            println!("Using keypair from SOLANA_KEYPAIR: {:?}", config.keypair_path);
        } else if let Ok(keypair_path) = std::env::var("KEYPAIR_PATH") {
            config.keypair_path = Some(PathBuf::from(keypair_path));
            println!("Using keypair from KEYPAIR_PATH: {:?}", config.keypair_path);
        } else if let Some(ref cli_config) = solana_cli_config {
            if let Some(ref keypair_path) = cli_config.keypair_path {
                config.keypair_path = Some(PathBuf::from(keypair_path));
                println!("Using keypair from Solana CLI config: {}", keypair_path);
            } else {
                println!("No keypair path specified - will use default: ~/.config/solana/id.json");
            }
        } else {
            println!("No keypair path specified - will use default: ~/.config/solana/id.json");
        }
        
        // Check for custom Jito tip
        if let Ok(tip) = std::env::var("JITO_TIP_LAMPORTS") {
            if let Ok(tip_amount) = tip.parse::<u64>() {
                config.jito_tip_lamports = tip_amount;
                println!("Using custom Jito tip: {} lamports", tip_amount);
            }
        }
        
        Ok(config)
    }
    
    /// Load keypair from configured path or Solana CLI default
    pub fn load_keypair(&self) -> Result<Keypair> {
        let keypair_path = if let Some(path) = &self.keypair_path {
            path.clone()
        } else {
            // Use Solana CLI default keypair location
            let home = std::env::var("HOME")
                .map_err(|_| AtlasError::Config("HOME environment variable not set".to_string()))?;
            PathBuf::from(home).join(".config/solana/id.json")
        };
        
        // Read and parse keypair file
        let keypair_bytes = std::fs::read(&keypair_path)
            .map_err(|e| AtlasError::Keypair(format!("Failed to read keypair file {:?}: {}", keypair_path, e)))?;
        
        let keypair_data: Vec<u8> = serde_json::from_slice(&keypair_bytes)
            .map_err(|e| AtlasError::Keypair(format!("Failed to parse keypair JSON: {}", e)))?;
        
        Keypair::try_from(&keypair_data[..])
            .map_err(|e| AtlasError::Keypair(format!("Invalid keypair bytes: {}", e)))
    }
}