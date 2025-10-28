# Atlas

Developer-friendly Rust library and CLI for trading on Solana via Titan protocol with intelligent configuration and revenue generation through Jito tips.

## Features

- **Simple API**: Easy-to-use library and CLI for Solana swaps
- **Token Symbol Support**: Use "SOL", "USDC" instead of long mint addresses
- **Auto-Configuration**: Reads from Solana CLI config by default
- **Non-Blocking Swaps**: Optional async transaction submission
- **Transaction Tracking**: Check transaction status anytime
- **Jito Integration**: Automatic MEV protection with configurable tips
- **WebSocket Streaming**: Real-time quote updates from Titan
- **Comprehensive Examples**: Including arbitrage bot and quote monitoring

## Quick Start (5 minutes)

### 1. Installation

```bash
git clone https://github.com/yourusername/atlas.git
cd atlas
cargo build --release
cargo run --bin atlas swap USDC JLP 1 --no-wait
```

#### Get Quote
```bash
atlas quote <INPUT> <OUTPUT> <AMOUNT>

# Examples:
atlas quote SOL USDC 1.0          # Quote for 1 SOL → USDC
atlas quote BONK USDC 1000000     # Quote for 1M BONK → USDC
```

#### Execute Swap (Blocking)
```bash
atlas swap <INPUT> <OUTPUT> <AMOUNT>

# Examples:
atlas swap SOL USDC 0.1           # Swap 0.1 SOL for USDC (waits for confirmation)
atlas swap USDC USDT 100          # Swap 100 USDC for USDT
```

#### Execute Swap (Non-Blocking)
```bash
atlas swap <INPUT> <OUTPUT> <AMOUNT> --no-wait

# Example:
atlas swap SOL USDC 0.1 --no-wait  # Submit and return immediately
```

#### View Configuration
```bash
atlas config
```

#### View Wallet Address
```bash
atlas address
```

## Library Usage

### Basic Swap

```rust
use atlas::Atlas;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize Atlas (auto-configures from environment)
    let atlas = Atlas::new().await?;
    
    // Execute swap (blocking until confirmed)
    let signature = atlas.swap(
        "So11111111111111111111111111111111111111112",  // SOL mint
        "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",  // USDC mint
        1_000_000_000  // 1 SOL in lamports
    ).await?;
    
    println!("Swap successful: {}", signature);
    Ok(())
}
```

### Using Token Symbols

```rust
use atlas::{Atlas, resolve_token};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let atlas = Atlas::new().await?;
    
    // Resolve symbols to mint addresses
    let sol_mint = resolve_token("SOL")?;
    let usdc_mint = resolve_token("USDC")?;
    
    // Swap 0.1 SOL for USDC
    let amount = (0.1 * 1_000_000_000.0) as u64;  // Convert to lamports
    let signature = atlas.swap(&sol_mint, &usdc_mint, amount).await?;
    
    println!("Swap: {}", signature);
    Ok(())
}
```

### Non-Blocking Swap with Status Tracking

```rust
use atlas::Atlas;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let atlas = Atlas::new().await?;
    
    // Submit transaction without waiting
    let signature = atlas.swap_with_options(
        "So11111111111111111111111111111111111111112",
        "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
        1_000_000_000,
        false  // Don't wait for confirmation
    ).await?;
    
    println!("Transaction submitted: {}", signature);
    
    // Check status later
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    let status = atlas.check_transaction_status(&signature).await?;
    println!("Status: {}", status);
    
    Ok(())
}
```

### Getting Quotes

```rust
use atlas::Atlas;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let atlas = Atlas::new().await?;
    
    // Get quote for 1 SOL → USDC
    let output_amount = atlas.quote(
        "So11111111111111111111111111111111111111112",
        "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
        1_000_000_000
    ).await?;
    
    // Convert to USDC (6 decimals)
    let usdc_amount = output_amount as f64 / 1_000_000.0;
    println!("Quote: 1 SOL = {} USDC", usdc_amount);
    
    Ok(())
}
```

## Configuration

Atlas uses a smart configuration system with fallbacks:

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `TITAN_API_KEY` | Titan API key (required) | None |
| `RPC_URL` or `SOLANA_RPC_URL` | Solana RPC endpoint | From Solana CLI config |
| `SOLANA_KEYPAIR` or `KEYPAIR_PATH` | Path to keypair file | From Solana CLI config |
| `JITO_TIP_LAMPORTS` | Jito tip amount | 100000 (0.0001 SOL) |

### Configuration Priority

1. Environment variables
2. Solana CLI config (`~/.config/solana/cli/config.yml`)
3. Defaults

### Example: Custom Configuration

```bash
export TITAN_API_KEY="your_key"
export RPC_URL="https://mainnet.helius-rpc.com/?api-key=your_helius_key"
export JITO_TIP_LAMPORTS="200000"  # 0.0002 SOL tip

atlas swap SOL USDC 0.1
```

## Examples

The `examples/` directory contains real-world usage examples:

### Simple Swap
```bash
cargo run --example simple_swap
```
Basic swap demonstrating the minimum code needed.

### Streaming Quotes
```bash
cargo run --example streaming_quotes
```
Real-time quote monitoring with price tracking and statistics.

### Arbitrage Bot
```bash
cargo run --example arb_bot
```
USDC/USDT arbitrage bot that:
- Monitors for arbitrage opportunities
- Executes when profit > $0.10
- Shows live dashboard with stats

## Token System

Atlas includes 13 preset tokens for easy access:

| Symbol | Name | Decimals |
|--------|------|----------|
| SOL | Solana | 9 |
| USDC | USD Coin | 6 |
| USDT | Tether USD | 6 |
| PYUSD | PayPal USD | 6 |
| WBTC | Wrapped Bitcoin | 8 |
| WETH | Wrapped Ethereum | 8 |
| JUP | Jupiter | 6 |
| RAY | Raydium | 6 |
| BONK | Bonk | 5 |
| WIF | dogwifhat | 6 |
| JTO | Jito | 9 |
| ORCA | Orca | 6 |
| MNGO | Mango | 6 |

You can also use full mint addresses for any token not in the preset list.

## How It Works

### Swap Flow

1. **Quote Request**: Atlas connects to Titan's WebSocket API
2. **Route Discovery**: Titan queries multiple DEXs (Jupiter, Raydium, Orca, etc.)
3. **Best Route**: Titan returns the route with highest output
4. **Transaction Build**: Atlas builds a Solana V0 transaction with:
   - Swap instructions from Titan
   - Jito tip for MEV protection
   - Address lookup tables for efficiency
5. **Sign & Submit**: Transaction is signed and submitted to Solana
6. **Confirmation**: Optional wait for on-chain confirmation

### Why Titan?

- Aggregates multiple DEX sources
- Finds best rates automatically
- Optimized routing for lowest slippage
- No direct smart contract risk

### Why Jito?

- MEV protection for your swaps
- Helps validators prioritize transactions
- Generates revenue (configurable tip amount)

## Troubleshooting

### "No TITAN_API_KEY found"
Set the environment variable:
```bash
export TITAN_API_KEY="your_key"
```

### "Failed to load keypair"
Ensure Solana CLI is configured or set `SOLANA_KEYPAIR`:
```bash
solana config set --keypair ~/.config/solana/id.json
```

### "Failed to connect to Titan"
Check your internet connection and verify the API key is valid.

### "Insufficient balance"
Ensure your wallet has:
- SOL for gas fees (~0.0001 SOL per transaction)
- SOL for Jito tip (default: 0.0001 SOL)
- Input token amount you're trying to swap

### Slow Transaction Confirmation
Use `--no-wait` flag for non-blocking swaps:
```bash
atlas swap SOL USDC 0.1 --no-wait
atlas status <signature>  # Check later
```

## Development

### Build
```bash
cargo build --release
```

### Run Tests
```bash
cargo test
```

### Build Examples
```bash
cargo build --examples
```

### Generate Documentation
```bash
cargo doc --open
```

## API Reference

### Atlas Methods

- `new()` - Create new Atlas instance with auto-configuration
- `quote(input_mint, output_mint, amount)` - Get swap quote
- `swap(input_mint, output_mint, amount)` - Execute swap (blocking)
- `swap_with_options(input_mint, output_mint, amount, wait)` - Execute swap with options
- `check_transaction_status(signature)` - Check transaction status
- `pubkey()` - Get wallet public key

### Token Helper Functions

- `resolve_token(symbol)` - Convert symbol to mint address
- `get_token_info(symbol)` - Get full token information
- `get_token_decimals(symbol)` - Get token decimals
- `list_tokens()` - List all preset tokens

## License

MIT

## Contributing

Contributions welcome! Please open an issue or PR.

## Support

For issues or questions:
- GitHub Issues: [yourusername/atlas/issues](https://github.com/yourusername/atlas/issues)
- Titan Protocol: [titan.exchange](https://titan.exchange)