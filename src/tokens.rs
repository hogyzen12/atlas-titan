//! Token definitions and resolution
//!
//! This module provides preset token addresses for major SPL tokens,
//! allowing users to use symbols like "SOL" instead of full addresses.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Token information from tokens.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenInfo {
    pub id: String,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// Load tokens from tokens.json file
fn load_tokens_from_file() -> Result<Vec<TokenInfo>, String> {
    let tokens_json = include_str!("../tokens.json");
    serde_json::from_str(tokens_json)
        .map_err(|e| format!("Failed to parse tokens.json: {}", e))
}

/// Get all supported token presets
fn get_tokens() -> HashMap<String, TokenInfo> {
    match load_tokens_from_file() {
        Ok(tokens) => {
            let mut map = HashMap::new();
            for token in tokens {
                // Index by both symbol (uppercase) and mint address
                map.insert(token.symbol.to_uppercase(), token.clone());
                map.insert(token.id.clone(), token);
            }
            map
        }
        Err(e) => {
            eprintln!("Warning: Failed to load tokens.json: {}", e);
            HashMap::new()
        }
    }
}

/// Resolve a token symbol or address to a mint address
///
/// Accepts:
/// - Token symbols (case-insensitive): "SOL", "usdc", "BONK", etc.
/// - Full mint addresses: "So11111111111111111111111111111111111111112"
pub fn resolve_token(token: &str) -> Result<String, String> {
    let tokens = get_tokens();
    
    // Check if it's a symbol (case-insensitive)
    let upper = token.to_uppercase();
    if let Some(info) = tokens.get(&upper) {
        return Ok(info.id.clone());
    }
    
    // Check if it's already a mint address
    if let Some(info) = tokens.get(token) {
        return Ok(info.id.clone());
    }
    
    // If it's a valid-looking address (43-44 characters), use it directly
    if token.len() == 44 || token.len() == 43 {
        return Ok(token.to_string());
    }
    
    Err(format!("Unknown token: '{}'. Use 'atlas tokens' to see available symbols.", token))
}

/// Get token info by symbol or mint address
pub fn get_token_info(token: &str) -> Option<TokenInfo> {
    let tokens = get_tokens();
    
    // Try uppercase symbol first
    let upper = token.to_uppercase();
    if let Some(info) = tokens.get(&upper) {
        return Some(info.clone());
    }
    
    // Try as mint address
    tokens.get(token).cloned()
}

/// Get decimals for a token by symbol or mint address
pub fn get_token_decimals(token: &str) -> Option<u8> {
    get_token_info(token).map(|info| info.decimals)
}

/// List all available token symbols (unique by symbol)
pub fn list_tokens() -> Vec<TokenInfo> {
    let tokens = get_tokens();
    let mut seen_symbols = std::collections::HashSet::new();
    let mut token_list = Vec::new();
    
    for token in tokens.values() {
        if seen_symbols.insert(token.symbol.clone()) {
            token_list.push(token.clone());
        }
    }
    
    token_list.sort_by(|a, b| a.symbol.cmp(&b.symbol));
    token_list
}