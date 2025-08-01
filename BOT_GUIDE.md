# 🚀 Solana MEV Bot - Complete Setup & Profit Guide

## 📋 Table of Contents
1. [Prerequisites](#prerequisites)
2. [Setup Instructions](#setup-instructions)
3. [Configuration Guide](#configuration-guide)
4. [Running the Bot](#running-the-bot)
5. [Profit Optimization](#profit-optimization)
6. [Risk Management](#risk-management)
7. [Monitoring & Logs](#monitoring--logs)
8. [Troubleshooting](#troubleshooting)
9. [Advanced Strategies](#advanced-strategies)

---

## 🔧 Prerequisites

### Required Accounts & Access
- **Solana Wallet**: With SOL for gas fees and trading capital
- **Jito Access**: Bundle submission privileges (apply at [jito.network](https://jito.network))
- **RPC Access**: High-performance Solana RPC (Helius, QuickNode, etc.)
- **DEX Accounts**: Accounts on supported DEXes (Orca, Jupiter, Raydium)

### Technical Requirements
- **Rust**: Latest stable version
- **Linux/Mac**: For optimal performance
- **High-speed internet**: Low latency connection
- **Sufficient capital**: Minimum 50-100 SOL recommended

---

## ⚙️ Setup Instructions

### Step 1: Environment Setup
```bash
# Clone and setup
git clone <your-repo>
cd solana-mev-bot
cp env.example .env
```

### Step 2: Install Dependencies
```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Build the bot
cargo build --release
```

### Step 3: Wallet Setup
```bash
# Generate a new wallet (if needed)
solana-keygen new --outfile ~/.config/solana/id.json

# Or use existing wallet
# Copy your keypair to ~/.config/solana/id.json
```

---

## ⚙️ Configuration Guide

### Essential Configuration (.env file)

```bash
# Jito Configuration (CRITICAL)
JITO_RPC_URL=https://jito-api.mainnet.jito.network
JITO_WS_URL=wss://jito-api.mainnet.jito.network
JITO_TIP=50000  # Tip for bundle priority (50k lamports = 0.00005 SOL)

# Solana Configuration
SOLANA_RPC_URL=https://your-rpc-endpoint.com  # Use high-performance RPC
SOLANA_WS_URL=wss://your-rpc-endpoint.com
WALLET_KEYPAIR_PATH=~/.config/solana/id.json

# MEV Detection Settings
MIN_PROFIT_THRESHOLD=500000    # 0.0005 SOL minimum profit
MAX_SLIPPAGE_THRESHOLD=0.03    # 3% slippage threshold
GAS_PRICE_MULTIPLIER=1.2       # 20% gas price premium

# Trading Limits
MAX_CONCURRENT_TRADES=3         # Limit concurrent trades
MAX_TRADE_SIZE=5000000000       # 5 SOL max trade size
MIN_TRADE_SIZE=50000000         # 0.05 SOL minimum trade

# Risk Management
MAX_SLIPPAGE_PERCENTAGE=1.5     # 1.5% max slippage
MAX_GAS_PRICE=10000            # Max gas price in lamports
EMERGENCY_STOP_THRESHOLD=10000000000  # 10 SOL loss limit

# Logging
LOG_LEVEL=info
```

### Configuration Tips

#### 🎯 **Profit Optimization Settings**
```bash
# Aggressive settings (higher risk, higher reward)
MIN_PROFIT_THRESHOLD=200000    # Lower profit threshold
MAX_SLIPPAGE_THRESHOLD=0.05    # Higher slippage tolerance
JITO_TIP=100000               # Higher tips for priority

# Conservative settings (lower risk, steady profits)
MIN_PROFIT_THRESHOLD=1000000   # Higher profit threshold
MAX_SLIPPAGE_THRESHOLD=0.02    # Lower slippage tolerance
JITO_TIP=25000                # Lower tips
```

#### ⚡ **Performance Settings**
```bash
# High-frequency trading
MAX_CONCURRENT_TRADES=5
MIN_TRADE_SIZE=10000000        # 0.01 SOL minimum
GAS_PRICE_MULTIPLIER=1.5       # 50% gas premium

# Conservative trading
MAX_CONCURRENT_TRADES=2
MIN_TRADE_SIZE=100000000       # 0.1 SOL minimum
GAS_PRICE_MULTIPLIER=1.1       # 10% gas premium
```

---

## 🚀 Running the Bot

### Basic Run
```bash
# Development mode
cargo run

# Production mode
cargo run --release
```

### Advanced Run Options
```bash
# Run with specific config
RUST_LOG=debug cargo run --release

# Run with custom config file
CONFIG_FILE=./custom_config.toml cargo run --release
```

### Background Running (Production)
```bash
# Using screen
screen -S mev-bot
cargo run --release
# Ctrl+A, D to detach

# Using tmux
tmux new-session -d -s mev-bot 'cargo run --release'

# Using systemd (Linux)
sudo systemctl enable mev-bot
sudo systemctl start mev-bot
```

---

## 💰 Profit Optimization

### 1. **Capital Requirements**
- **Minimum**: 50 SOL for testing
- **Recommended**: 200-500 SOL for serious trading
- **Optimal**: 1000+ SOL for maximum efficiency

### 2. **Profit Strategies**

#### 🎯 **Front-Running Strategy**
```bash
# Target large trades (>10 SOL)
MIN_TRADE_SIZE=10000000000     # 10 SOL minimum
MAX_SLIPPAGE_THRESHOLD=0.05    # 5% slippage tolerance

# Focus on high-volume tokens
# USDC/SOL, USDT/SOL, mSOL/SOL pairs
```

#### ⚡ **Speed Optimization**
```bash
# Use high-performance RPC
SOLANA_RPC_URL=https://your-premium-rpc.com

# Increase tip for priority
JITO_TIP=100000               # 0.0001 SOL tip

# Lower profit thresholds for more opportunities
MIN_PROFIT_THRESHOLD=200000   # 0.0002 SOL minimum profit
```

### 3. **Market Conditions**

#### 📈 **Bull Market Settings**
```bash
# More aggressive during bull markets
MAX_SLIPPAGE_THRESHOLD=0.08    # 8% slippage tolerance
MIN_PROFIT_THRESHOLD=100000    # Lower profit threshold
MAX_CONCURRENT_TRADES=5        # More concurrent trades
```

#### 📉 **Bear Market Settings**
```bash
# More conservative during bear markets
MAX_SLIPPAGE_THRESHOLD=0.02    # 2% slippage tolerance
MIN_PROFIT_THRESHOLD=500000    # Higher profit threshold
MAX_CONCURRENT_TRADES=2        # Fewer concurrent trades
```

---

## 🛡️ Risk Management

### 1. **Capital Protection**
```bash
# Set strict limits
EMERGENCY_STOP_THRESHOLD=5000000000  # 5 SOL loss limit
MAX_TRADE_SIZE=2000000000            # 2 SOL max trade
MAX_CONCURRENT_TRADES=3              # Limit concurrent trades
```

### 2. **Slippage Protection**
```bash
# Conservative slippage settings
MAX_SLIPPAGE_PERCENTAGE=1.0          # 1% max slippage
MAX_SLIPPAGE_THRESHOLD=0.02          # 2% threshold
```

### 3. **Gas Price Protection**
```bash
# Prevent overpaying for gas
MAX_GAS_PRICE=8000                   # Max gas price
GAS_PRICE_MULTIPLIER=1.1             # 10% premium max
```

### 4. **Emergency Procedures**
```bash
# Stop bot immediately
pkill -f "cargo run"

# Check for losses
tail -f logs/trades.csv | grep "FAILED"

# Emergency wallet transfer
solana transfer <backup-wallet> <amount> --keypair ~/.config/solana/id.json
```

---

## 📊 Monitoring & Logs

### 1. **Real-time Monitoring**
```bash
# Watch logs in real-time
tail -f logs/trades.json

# Monitor profit/loss
tail -f logs/trades.csv | grep "SUCCESS"

# Check bot health
ps aux | grep "cargo run"
```

### 2. **Log Analysis**
```bash
# Analyze successful trades
grep "SUCCESS" logs/trades.csv | wc -l

# Calculate total profit
awk -F',' '/SUCCESS/ {sum += $5} END {print "Total profit: " sum " lamports"}' logs/trades.csv

# Find most profitable pools
awk -F',' '/SUCCESS/ {print $3}' logs/trades.csv | sort | uniq -c | sort -nr
```

### 3. **Performance Metrics**
```bash
# Success rate
SUCCESS_COUNT=$(grep "SUCCESS" logs/trades.csv | wc -l)
TOTAL_COUNT=$(wc -l < logs/trades.csv)
echo "Success rate: $((SUCCESS_COUNT * 100 / TOTAL_COUNT))%"

# Average profit per trade
awk -F',' '/SUCCESS/ {sum += $5; count++} END {print "Avg profit: " sum/count " lamports"}' logs/trades.csv
```

---

## 🔧 Troubleshooting

### Common Issues

#### 1. **Connection Errors**
```bash
# Check RPC connectivity
curl -X POST -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":1,"method":"getHealth"}' $SOLANA_RPC_URL

# Check Jito access
curl -X POST -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":1,"method":"getBundleStatus"}' $JITO_RPC_URL
```

#### 2. **Wallet Issues**
```bash
# Check wallet balance
solana balance --keypair ~/.config/solana/id.json

# Check wallet permissions
ls -la ~/.config/solana/id.json
```

#### 3. **Build Errors**
```bash
# Clean and rebuild
cargo clean
cargo build --release

# Update dependencies
cargo update
```

#### 4. **Performance Issues**
```bash
# Check system resources
htop
df -h
free -h

# Optimize system
echo 'net.core.rmem_max=134217728' >> /etc/sysctl.conf
echo 'net.core.wmem_max=134217728' >> /etc/sysctl.conf
sysctl -p
```

---

## 🎯 Advanced Strategies

### 1. **Multi-Bot Setup**
```bash
# Run multiple bots with different strategies
# Bot 1: Conservative
cp .env .env.bot1
# Edit .env.bot1 with conservative settings

# Bot 2: Aggressive
cp .env .env.bot2
# Edit .env.bot2 with aggressive settings

# Run both
RUST_LOG=info cargo run --release &
RUST_LOG=info cargo run --release &
```

### 2. **Geographic Distribution**
```bash
# Run bots in different locations for better latency
# Use different RPC endpoints
SOLANA_RPC_URL=https://us-east.rpc.com
SOLANA_RPC_URL=https://eu-west.rpc.com
SOLANA_RPC_URL=https://asia.rpc.com
```

### 3. **Token-Specific Strategies**
```bash
# Focus on specific token pairs
# USDC/SOL pairs
MIN_TRADE_SIZE=50000000        # 0.05 SOL minimum
MAX_SLIPPAGE_THRESHOLD=0.03    # 3% slippage

# mSOL/SOL pairs
MIN_TRADE_SIZE=100000000       # 0.1 SOL minimum
MAX_SLIPPAGE_THRESHOLD=0.02    # 2% slippage
```

### 4. **Time-Based Strategies**
```bash
# High activity periods (UTC)
# 14:00-22:00 UTC: More aggressive
MAX_CONCURRENT_TRADES=5
MIN_PROFIT_THRESHOLD=100000

# Low activity periods (UTC)
# 22:00-14:00 UTC: More conservative
MAX_CONCURRENT_TRADES=2
MIN_PROFIT_THRESHOLD=500000
```

---

## 📈 Expected Performance

### Conservative Settings
- **Success Rate**: 60-70%
- **Daily Profit**: 0.1-0.5 SOL
- **Risk Level**: Low
- **Capital Required**: 100-200 SOL

### Aggressive Settings
- **Success Rate**: 40-50%
- **Daily Profit**: 0.5-2 SOL
- **Risk Level**: High
- **Capital Required**: 500-1000 SOL

### Optimal Settings
- **Success Rate**: 50-60%
- **Daily Profit**: 0.3-1 SOL
- **Risk Level**: Medium
- **Capital Required**: 200-500 SOL

---

## ⚠️ Important Warnings

### 🚨 **Risk Disclaimer**
- MEV trading is highly risky
- You can lose your entire capital
- Only trade with money you can afford to lose
- Past performance doesn't guarantee future results

### 🔒 **Security Best Practices**
- Use dedicated wallets for MEV trading
- Never share your private keys
- Use hardware wallets for large amounts
- Regularly backup your configuration

### 📊 **Monitoring Requirements**
- Monitor the bot 24/7 initially
- Set up alerts for large losses
- Keep detailed logs of all trades
- Regularly review and adjust settings

---

## 🎯 Quick Start Checklist

- [ ] Install Rust and dependencies
- [ ] Set up Solana wallet with sufficient SOL
- [ ] Get Jito access and API keys
- [ ] Configure high-performance RPC
- [ ] Edit .env file with your settings
- [ ] Test with small amounts first
- [ ] Monitor logs and performance
- [ ] Adjust settings based on results
- [ ] Scale up gradually

---

## 📞 Support

If you encounter issues:
1. Check the logs in `logs/` directory
2. Review this guide for common solutions
3. Check your configuration settings
4. Ensure you have proper access to Jito and RPC services

**Remember**: Start small, monitor closely, and scale up gradually as you gain experience with the bot's behavior in different market conditions.

---

*Last updated: $(date)*
*Version: 1.0* 