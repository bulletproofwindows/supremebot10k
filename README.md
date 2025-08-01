# Solana MEV Bot

A Rust-based MEV (Maximal Extractable Value) bot for Solana that performs front-running using Jito bundles.

## Features

- **Real-time Bundle Monitoring**: Connects to Jito's BundleStream to monitor incoming transactions
- **MEV Detection**: Analyzes swap transactions from popular DEXes (Orca, Jupiter, Raydium, Serum)
- **Front-running**: Builds and submits front-run transactions before victim trades
- **Profit Simulation**: Estimates potential profits and slippage impact
- **Comprehensive Logging**: Tracks all trades and generates statistics
- **Risk Management**: Configurable limits and safety thresholds

## Architecture

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Jito Stream   │───▶│  MEV Detector   │───▶│ Transaction     │
│   (BundleStream)│    │  (detect_swap)  │    │ Builder         │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                                │                        │
                                ▼                        ▼
                       ┌─────────────────┐    ┌─────────────────┐
                       │   Bundle        │    │   Trade Logger  │
                       │   Submitter     │    │   (CSV/JSON)    │
                       └─────────────────┘    └─────────────────┘
```

## Modules

- **`jito_stream.rs`**: Connects to Jito's BundleStream using gRPC
- **`mev_detector.rs`**: Analyzes transactions for MEV opportunities
- **`transaction_builder.rs`**: Builds front-run transactions
- **`bundle_submitter.rs`**: Submits bundles to Jito with proper tips
- **`logger.rs`**: Comprehensive logging and statistics
- **`config.rs`**: Configuration management

## Setup

### Prerequisites

- Rust 1.70+
- Solana CLI tools
- A Solana wallet with SOL for tips

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd solana-mev-bot
```

2. Install dependencies:
```bash
cargo build
```

3. Configure environment:
```bash
cp env.example .env
# Edit .env with your settings
```

4. Set up your Solana wallet:
```bash
solana-keygen new
# Or use existing keypair
```

### Configuration

Copy `env.example` to `.env` and configure:

```bash
# Jito Configuration
JITO_RPC_URL=https://jito-api.mainnet.jito.network
JITO_TIP=10000

# Solana Configuration
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
WALLET_KEYPAIR_PATH=~/.config/solana/id.json

# MEV Detection
MIN_PROFIT_THRESHOLD=1000000  # 0.001 SOL
MAX_SLIPPAGE_THRESHOLD=0.05   # 5%

# Trading Limits
MAX_TRADE_SIZE=1000000000      # 1 SOL
MIN_TRADE_SIZE=10000000        # 0.01 SOL
```

## Usage

### Development Mode

```bash
cargo run
```

### Production Mode

```bash
cargo build --release
./target/release/solana-mev-bot
```

## How It Works

1. **Bundle Monitoring**: The bot connects to Jito's BundleStream to receive real-time transaction bundles
2. **MEV Detection**: Each transaction is analyzed for swap instructions from supported DEXes
3. **Impact Calculation**: The bot simulates the price impact of large trades
4. **Front-run Execution**: If profitable, builds a front-run transaction
5. **Bundle Submission**: Submits the front-run transaction as a Jito bundle with tips
6. **Logging**: Records all activities for analysis

## Supported DEXes

- **Orca**: `9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM`
- **Jupiter**: `JUP4Fb2cqiRUcaTHdrPC8h2gNsA2ETXiPDD33WcGuJB`
- **Raydium**: `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`
- **Serum**: `9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin`

## Logging

The bot generates comprehensive logs:

- **JSON Logs**: `logs/mev_trades_YYYYMMDD_HHMMSS.json`
- **CSV Logs**: `logs/mev_trades_YYYYMMDD_HHMMSS.csv`
- **Console Output**: Real-time status updates

### Log Format

```json
{
  "timestamp": "2024-01-15T10:30:00Z",
  "victim_address": "ABC123...",
  "token_in": "SOL",
  "token_out": "USDC",
  "victim_amount": 1000000000,
  "estimated_slippage": 0.03,
  "front_run_tx_signature": "XYZ789...",
  "result": "SUCCESS",
  "profit_estimate": 50000,
  "tip_amount": 10000
}
```

## Risk Management

- **Minimum Profit Threshold**: Only execute trades above profit threshold
- **Maximum Trade Size**: Limit exposure per trade
- **Slippage Limits**: Avoid trades with excessive slippage
- **Emergency Stop**: Automatic shutdown on significant losses

## TODO

- [ ] Implement back-running functionality
- [ ] Add sandwich attack capabilities
- [ ] Improve pool state fetching
- [ ] Add more DEX support
- [ ] Implement advanced profit calculation
- [ ] Add WebSocket reconnection logic
- [ ] Improve error handling and retry mechanisms

## Disclaimer

This software is for educational purposes only. MEV extraction may be considered predatory trading and could be against the terms of service of some platforms. Use at your own risk and ensure compliance with applicable laws and regulations.

## License

MIT License - see LICENSE file for details. 