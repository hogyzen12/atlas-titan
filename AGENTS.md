# Atlas - AI/LLM Agent Guidelines

This document provides comprehensive guidance for AI assistants and LLMs working with the Atlas codebase.

## Codebase Overview

Atlas is a developer-friendly Rust library and CLI for trading on Solana via Titan protocol. It provides:
- Simple API for Solana swaps through Titan aggregator
- Token symbol resolution (e.g., "SOL" instead of mint addresses)
- Auto-configuration from Solana CLI
- Non-blocking transaction submission
- Jito MEV protection with configurable tips

## Architecture

### Core Components

```
atlas/
├── src/
│   ├── lib.rs              # Main Atlas library API
│   ├── config.rs           # Configuration system with smart fallbacks
│   ├── tokens.rs           # Token resolution and preset management
│   ├── error.rs            # Error types and Result alias
│   ├── titan/              # Titan protocol integration
│   │   ├── mod.rs          # TitanClient WebSocket interface
│   │   ├── types.rs        # Titan API types (MessagePack serialization)
│   │   └── transaction_builder.rs  # Transaction construction
│   └── bin/
│       └── atlas.rs        # CLI interface
├── examples/
│   ├── simple_swap.rs      # Basic swap example
│   ├── streaming_quotes.rs # Real-time quote monitoring
│   └── arb_bot.rs          # Arbitrage bot example
├── tokens.json             # Token preset definitions
└── titan-key.md            # Titan API key (JWT token)
```

### Component Relationships

1. **Atlas** (`src/lib.rs`) - Main entry point
   - Uses **Config** for configuration
   - Uses **TitanClient** for quote/route retrieval
   - Uses **transaction_builder** to construct Solana transactions
   - Uses **tokens** module for symbol resolution

2. **TitanClient** (`src/titan/mod.rs`) - WebSocket client
   - Connects to Titan's WebSocket API
   - Uses MessagePack for serialization
   - Streams real-time quotes
   - Returns **SwapRoute** with transaction instructions

3. **transaction_builder** (`src/titan/transaction_builder.rs`) - Transaction construction
   - Converts Titan routes to Solana V0 transactions
   - Fetches address lookup tables from RPC
   - Adds Jito tip instructions
   - Returns serialized transaction bytes

4. **Config** (`src/config.rs`) - Configuration management
   - Reads from environment variables
   - Falls back to Solana CLI config
   - Provides defaults for missing values

5. **tokens** (`src/tokens.rs`) - Token management
   - Loads presets from tokens.json
   - Resolves symbols to mint addresses
   - Provides decimal information

## Key Patterns and Conventions

### 1. Token Resolution

**Pattern**: Always resolve token symbols before using them in swaps/quotes.

```rust
// Good
let input_mint = resolve_token("SOL")?;
let output_mint = resolve_token("USDC")?;
atlas.swap(&input_mint, &output_mint, amount).await?;

// Also valid (direct mint address)
atlas.swap("So111...", "EPjF...", amount).await?;
```

**Implementation**: Token resolution is in `src/tokens.rs` and uses `tokens.json` for presets.

### 2. Amount Handling

**Pattern**: All amounts are in base units (lamports, not human-readable).

```rust
// SOL has 9 decimals
let one_sol = 1_000_000_000;  // 1 SOL = 1,000,000,000 lamports

// USDC has 6 decimals
let one_usdc = 1_000_000;     // 1 USDC = 1,000,000 lamports

// Convert from human-readable
let amount = (0.1 * 10_f64.powi(decimals as i32)) as u64;
```

**Important**: Use `get_token_decimals(symbol)` to get correct decimal places for conversions.

### 3. Configuration Priority

**Pattern**: Environment variables > Solana CLI config > Defaults

```rust
// Check order in Config::from_env():
1. TITAN_API_KEY (env var) - REQUIRED
2. RPC_URL or SOLANA_RPC_URL (env var) → Solana CLI config → default
3. SOLANA_KEYPAIR or KEYPAIR_PATH (env var) → Solana CLI config
4. JITO_TIP_LAMPORTS (env var) → default (100000)
```

**When modifying**: Add new config fields following this priority pattern.

### 4. Error Handling

**Pattern**: Use the `Result<T>` alias with `AtlasError`.

```rust
// Good
pub async fn swap(&self, ...) -> Result<String> {
    // ...
}

// Error conversion
titan_client.connect().await
    .map_err(|e| AtlasError::TitanApi(e))?;
```

**Error Types**:
- `Config(String)` - Configuration errors
- `TitanApi(String)` - Titan WebSocket/API errors
- `Rpc(String)` - Solana RPC errors
- `Transaction(String)` - Transaction building/signing errors
- `Other(String)` - General errors

### 5. Logging Pattern

**Pattern**: Use println! for user-facing output, structured with checkmarks.

```rust
println!("Building transaction from Titan route");
println!("  Instructions: {}", count);
println!("  ✓ Converted {} instructions", count);
println!("  ⏳ Submitting transaction...");
println!("  ✓ Transaction confirmed!");
```

**Style Guide**:
- Use `✓` for completed steps
- Use `⏳` for in-progress/waiting steps
- Indent sub-steps with 2 spaces
- Keep messages concise and actionable

### 6. Async/Await

**Pattern**: All I/O operations are async.

```rust
// Network operations
pub async fn connect(&self) -> Result<()> { ... }
pub async fn swap(&self, ...) -> Result<String> { ... }

// Main function
#[tokio::main]
async fn main() -> Result<()> { ... }
```

**Important**: Use `#[tokio::main]` for entry points, not `#[async_std::main]`.

## Adding New Features

### Adding a New Token

1. Edit `tokens.json` and add the token:
```json
{
  "symbol": "NEW",
  "name": "New Token",
  "mint": "mint_address_here",
  "decimals": 6
}
```

2. No code changes needed - tokens.rs loads this automatically

### Adding a New CLI Command

1. Add variant to `Commands` enum in `src/bin/atlas.rs`:
```rust
#[derive(Subcommand)]
enum Commands {
    // ... existing commands ...
    
    /// New command description
    NewCommand {
        /// Parameter description
        #[arg(short, long)]
        param: String,
    },
}
```

2. Add handler in match statement:
```rust
Commands::NewCommand { param } => {
    // Implementation
    println!("Handling new command with: {}", param);
}
```

### Adding a New Library Method

1. Add public method to `Atlas` struct in `src/lib.rs`:
```rust
impl Atlas {
    /// Description of what this does
    ///
    /// # Arguments
    /// * `arg` - Description
    ///
    /// # Returns
    /// Description of return value
    pub async fn new_method(&self, arg: String) -> Result<String> {
        // Implementation
        Ok(result)
    }
}
```

2. Update README.md with usage example
3. Consider adding an example in `examples/`

### Modifying Transaction Building

**Location**: `src/titan/transaction_builder.rs`

**Important Considerations**:
- V0 transactions use address lookup tables for compression
- Jito tip is added as final instruction
- All Titan instructions must be converted from their MessagePack format
- Recent blockhash must be fetched from RPC
- Signature placeholder must be set before serialization

**Pattern for modifications**:
```rust
// 1. Convert Titan instructions
let instructions = convert_titan_instructions(&route.instructions)?;

// 2. Fetch lookup tables
let lookup_tables = fetch_lookup_table_accounts(&route.address_lookup_tables, rpc_url).await?;

// 3. Add Jito tip (optional)
if let Some(tip) = jito_tip_lamports {
    instructions.push(create_jito_tip_instruction(tip, payer)?);
}

// 4. Compile V0 message
let message = v0::Message::try_compile(&payer, &instructions, &lookup_tables, blockhash)?;

// 5. Serialize with placeholder signature
let transaction = VersionedTransaction {
    signatures: vec![SolanaSignature::default()],
    message: VersionedMessage::V0(message),
};
```

## Testing Guidelines

### Unit Tests

**Pattern**: Add `#[cfg(test)]` module at bottom of file.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_name() {
        let result = function_to_test();
        assert_eq!(result, expected);
    }
}
```

### Integration Testing

**Pattern**: Use examples for integration tests.

```rust
// examples/test_feature.rs
use atlas::Atlas;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let atlas = Atlas::new().await?;
    
    // Test the feature
    let result = atlas.feature().await?;
    
    println!("Test passed: {}", result);
    Ok(())
}
```

Run with:
```bash
cargo run --example test_feature
```

### Manual Testing Checklist

Before committing changes:
1. Run `cargo build --release` - must succeed
2. Run `cargo test` - all tests pass
3. Test CLI commands:
   - `atlas tokens` - list tokens
   - `atlas quote SOL USDC 1.0` - get quote
   - `atlas config` - show config
4. Test examples:
   - `cargo run --example simple_swap`
   - `cargo run --example streaming_quotes`

## Titan Integration

### WebSocket Protocol

Titan uses WebSocket with MessagePack binary serialization.

**Connection Flow**:
1. Connect to `wss://partners.api.titan.exchange/api/v1/ws`
2. Send Authorization header with Bearer token
3. Receive welcome message (101)
4. Send/receive MessagePack encoded messages

**Message Format**:
```rust
#[derive(Serialize)]
struct Request {
    id: u32,              // Request ID
    data: RequestData,    // Command + parameters
}

#[derive(Deserialize)]
struct Response {
    id: u32,              // Matching request ID
    data: ResponseData,   // Result data
}
```

**Key Commands**:
- `NewSwapQuoteStream` - Start streaming quotes
- `StopStream` - Stop a stream
- `Close` - Close connection

### Quote Streaming

**Pattern**: Request stream, collect quotes, stop stream, select best.

```rust
// 1. Start stream
let stream_id = titan_client.request_swap_quotes(...).await?;

// 2. Collect quotes (happens automatically)
// TitanClient receives and stores quotes internally

// 3. Stop stream
titan_client.stop_stream(stream_id).await?;

// 4. Get best quote
let (provider, route) = titan_client.get_best_route();
```

### Route Structure

A Titan route contains:
- `instructions: Vec<Instruction>` - Transaction instructions
- `address_lookup_tables: Vec<Pubkey>` - Lookup table addresses
- `out_amount: u64` - Expected output amount in lamports
- `in_amount: u64` - Input amount in lamports

## Code Style

### Naming Conventions

- **Modules**: `snake_case` (e.g., `transaction_builder`)
- **Structs/Enums**: `PascalCase` (e.g., `TitanClient`, `SwapRoute`)
- **Functions/Methods**: `snake_case` (e.g., `get_quote`, `build_transaction`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `DEFAULT_JITO_TIP`)
- **Type Aliases**: `PascalCase` (e.g., `Result<T>`)

### Documentation

All public items must have doc comments:

```rust
/// Brief description (one line)
///
/// Longer description if needed.
///
/// # Arguments
/// * `param` - Description
///
/// # Returns
/// Description of return value
///
/// # Example
/// ```
/// let result = function(arg);
/// ```
pub fn function(param: Type) -> Result<Type> { ... }
```

### Import Organization

Group imports by source:

```rust
// Standard library
use std::sync::Arc;
use std::str::FromStr;

// External crates
use tokio::time::Duration;
use serde::{Serialize, Deserialize};

// Solana SDK
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Keypair;

// Internal modules
use crate::config::Config;
use crate::error::Result;
```

## Common Pitfalls

### 1. Token Decimals

**Problem**: Hardcoding decimal values for all tokens.

```rust
// Wrong - assumes all tokens have 9 decimals
let amount = (1.0 * 1_000_000_000.0) as u64;

// Correct - use actual token decimals
let decimals = get_token_decimals("USDC")?;  // Returns 6
let amount = (1.0 * 10_f64.powi(decimals as i32)) as u64;
```

### 2. Blocking in Async

**Problem**: Using blocking operations in async context.

```rust
// Wrong
pub async fn process(&self) -> Result<()> {
    std::thread::sleep(Duration::from_secs(1));  // Blocks thread!
}

// Correct
pub async fn process(&self) -> Result<()> {
    tokio::time::sleep(Duration::from_secs(1)).await;
}
```

### 3. Not Handling Optional Config

**Problem**: Unwrapping optional config values.

```rust
// Wrong
let api_key = config.titan_api_key.unwrap();  // Panic if None!

// Correct
let api_key = config.titan_api_key
    .ok_or(AtlasError::Config("Titan API key required".to_string()))?;
```

### 4. Forgetting to Close Resources

**Problem**: Not closing WebSocket connections.

```rust
// Wrong
let titan_client = TitanClient::new(...);
titan_client.connect().await?;
let result = titan_client.get_quotes(...).await?;
// Connection left open!

// Correct
let titan_client = TitanClient::new(...);
titan_client.connect().await?;
let result = titan_client.get_quotes(...).await?;
let _ = titan_client.close().await;  // Clean up
```

## Performance Considerations

### 1. WebSocket Reuse

For multiple operations, reuse the TitanClient connection instead of reconnecting:

```rust
// Less efficient
for pair in pairs {
    let client = TitanClient::new(...);
    client.connect().await?;
    let quote = client.get_quote(...).await?;
    client.close().await?;
}

// More efficient
let client = TitanClient::new(...);
client.connect().await?;
for pair in pairs {
    let quote = client.get_quote(...).await?;
}
client.close().await?;
```

### 2. Minimize RPC Calls

Batch operations when possible:

```rust
// Get blockhash once for multiple transactions
let blockhash = rpc_client.get_latest_blockhash()?;

for swap in swaps {
    build_transaction(..., blockhash, ...)?;  // Reuse blockhash
}
```

### 3. Non-Blocking Operations

Use `swap_with_options(..., false)` for high-frequency trading:

```rust
// Submit multiple transactions without waiting
for swap in swaps {
    let sig = atlas.swap_with_options(input, output, amount, false).await?;
    signatures.push(sig);
}

// Check status later
for sig in signatures {
    let status = atlas.check_transaction_status(&sig).await?;
}
```

## Security Considerations

### 1. Keypair Handling

- Never log private keys
- Use `Arc<Keypair>` to avoid copying
- Load from secure file paths only

### 2. API Keys

- Store in environment variables, not code
- Don't commit keys to git
- Use `.gitignore` for sensitive files

### 3. Transaction Validation

- Always verify route output amounts match expectations
- Set appropriate slippage limits
- Validate transaction signatures before submission

## Extending the System

### Adding Support for New DEX Aggregators

To add a new aggregator (e.g., Jupiter direct):

1. Create new module `src/jupiter/mod.rs`
2. Implement similar interface to TitanClient
3. Update Atlas to support both:
```rust
pub enum Aggregator {
    Titan(TitanClient),
    Jupiter(JupiterClient),
}

impl Atlas {
    pub async fn swap_with_aggregator(
        &self,
        aggregator: Aggregator,
        ...
    ) -> Result<String> {
        match aggregator {
            Aggregator::Titan(client) => // Use Titan
            Aggregator::Jupiter(client) => // Use Jupiter
        }
    }
}
```

### Adding Custom Jito Strategies

To implement custom tip strategies:

1. Add trait in `src/jito.rs`:
```rust
pub trait TipStrategy {
    fn calculate_tip(&self, swap_amount: u64) -> u64;
}
```

2. Implement strategies:
```rust
pub struct FixedTip(u64);
pub struct PercentageTip(f64);
```

3. Use in config:
```rust
pub struct Config {
    pub tip_strategy: Box<dyn TipStrategy>,
}
```

## Summary

Key principles when working with Atlas:
1. Follow Rust async/await patterns
2. Use proper error handling with Result<T>
3. Respect token decimal places
4. Close resources (WebSocket connections)
5. Document public APIs
6. Add examples for new features
7. Test with small amounts first
8. Keep user-facing output clear and actionable

For questions or clarifications, refer to:
- README.md for user documentation
- Inline code comments for implementation details
- Examples for usage patterns