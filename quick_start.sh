#!/bin/bash

# 🚀 Solana MEV Bot - Quick Start Script
# This script will help you set up and run your MEV bot

set -e  # Exit on any error

echo "🚀 Solana MEV Bot - Quick Start"
echo "================================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_header() {
    echo -e "${BLUE}$1${NC}"
}

# Check if Rust is installed
check_rust() {
    print_status "Checking Rust installation..."
    if ! command -v rustc &> /dev/null; then
        print_warning "Rust not found. Installing Rust..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source ~/.cargo/env
        print_status "Rust installed successfully!"
    else
        print_status "Rust is already installed."
    fi
}

# Check if Solana CLI is installed
check_solana() {
    print_status "Checking Solana CLI installation..."
    if ! command -v solana &> /dev/null; then
        print_warning "Solana CLI not found. Installing..."
        sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
        export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
        print_status "Solana CLI installed successfully!"
    else
        print_status "Solana CLI is already installed."
    fi
}

# Setup environment file
setup_env() {
    print_status "Setting up environment configuration..."
    
    if [ ! -f .env ]; then
        cp env.example .env
        print_status "Created .env file from template"
    else
        print_warning ".env file already exists. Skipping..."
    fi
    
    print_header "⚠️  IMPORTANT: You need to edit .env file with your settings!"
    echo "Key settings to configure:"
    echo "  - WALLET_KEYPAIR_PATH: Path to your Solana wallet"
    echo "  - SOLANA_RPC_URL: Your Solana RPC endpoint"
    echo "  - JITO_RPC_URL: Your Jito RPC endpoint"
    echo "  - JITO_TIP: Tip amount for bundle priority"
}

# Build the project
build_project() {
    print_status "Building the MEV bot..."
    cargo build --release
    print_status "Build completed successfully!"
}

# Check wallet setup
check_wallet() {
    print_status "Checking wallet configuration..."
    
    if [ -f ~/.config/solana/id.json ]; then
        print_status "Wallet found at ~/.config/solana/id.json"
        
        # Check wallet balance
        WALLET_BALANCE=$(solana balance --keypair ~/.config/solana/id.json 2>/dev/null || echo "0")
        print_status "Wallet balance: $WALLET_BALANCE"
        
        if [[ "$WALLET_BALANCE" == "0" ]]; then
            print_warning "Wallet balance is 0. You need SOL for gas fees!"
        fi
    else
        print_warning "No wallet found at ~/.config/solana/id.json"
        echo "You can create a new wallet with: solana-keygen new --outfile ~/.config/solana/id.json"
    fi
}

# Create logs directory
setup_logs() {
    print_status "Setting up logs directory..."
    mkdir -p logs
    print_status "Logs directory created at ./logs"
}

# Show configuration tips
show_config_tips() {
    print_header "📋 Configuration Tips:"
    echo ""
    echo "🎯 For Conservative Trading:"
    echo "  MIN_PROFIT_THRESHOLD=1000000    # 0.001 SOL minimum"
    echo "  MAX_SLIPPAGE_THRESHOLD=0.02     # 2% slippage"
    echo "  JITO_TIP=25000                  # 0.000025 SOL tip"
    echo ""
    echo "⚡ For Aggressive Trading:"
    echo "  MIN_PROFIT_THRESHOLD=200000     # 0.0002 SOL minimum"
    echo "  MAX_SLIPPAGE_THRESHOLD=0.05     # 5% slippage"
    echo "  JITO_TIP=100000                 # 0.0001 SOL tip"
    echo ""
    echo "🛡️  Risk Management:"
    echo "  EMERGENCY_STOP_THRESHOLD=5000000000  # 5 SOL loss limit"
    echo "  MAX_CONCURRENT_TRADES=3              # Limit concurrent trades"
    echo "  MAX_TRADE_SIZE=2000000000            # 2 SOL max trade"
}

# Show running instructions
show_running_instructions() {
    print_header "🚀 How to Run Your Bot:"
    echo ""
    echo "1. Edit your .env file with your settings:"
    echo "   nano .env"
    echo ""
    echo "2. Run in development mode:"
    echo "   cargo run"
    echo ""
    echo "3. Run in production mode:"
    echo "   cargo run --release"
    echo ""
    echo "4. Run with debug logging:"
    echo "   RUST_LOG=debug cargo run --release"
    echo ""
    echo "5. Run in background:"
    echo "   nohup cargo run --release > bot.log 2>&1 &"
    echo ""
    echo "📊 Monitor your bot:"
    echo "   tail -f logs/trades.json"
    echo "   tail -f bot.log"
}

# Main execution
main() {
    print_header "Starting MEV Bot Setup..."
    echo ""
    
    # Check prerequisites
    check_rust
    check_solana
    
    # Setup project
    setup_env
    setup_logs
    
    # Build project
    build_project
    
    # Check wallet
    check_wallet
    
    echo ""
    print_header "✅ Setup Complete!"
    echo ""
    
    show_config_tips
    echo ""
    show_running_instructions
    echo ""
    
    print_header "📚 Additional Resources:"
    echo "  - Read BOT_GUIDE.md for detailed instructions"
    echo "  - Check README.md for project overview"
    echo "  - Review logs/ directory for trade history"
    echo ""
    
    print_warning "⚠️  IMPORTANT REMINDERS:"
    echo "  - MEV trading is highly risky"
    echo "  - Only trade with money you can afford to lose"
    echo "  - Start with small amounts and scale up gradually"
    echo "  - Monitor your bot closely, especially at first"
    echo "  - Keep your private keys secure"
    echo ""
    
    print_status "🎉 Your MEV bot is ready to go!"
    echo "Edit .env file and run: cargo run --release"
}

# Run main function
main "$@" 