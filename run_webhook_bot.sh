#!/bin/bash

# Run MEV Bot with Webhook Mode

echo "🤖 Starting Solana MEV Bot (Webhook Mode)..."

# Check if .env exists
if [ ! -f .env ]; then
    echo "❌ .env file not found. Please create one based on .env.example"
    exit 1
fi

# Build and run the bot
echo "🔨 Building bot..."
cargo build --release

if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    echo "🚀 Starting bot..."
    echo ""
    echo "📱 The bot is now running with webhook mode!"
    echo "🌐 Webhook server: http://localhost:3000/webhook"
    echo "📱 Send commands to your Telegram bot:"
    echo "   /help - Show available commands"
    echo "   /balance - Check wallet balance"
    echo "   /stats - Show trading statistics"
    echo "   /pause - Pause trading"
    echo "   /resume - Resume trading"
    echo ""
    echo "Press Ctrl+C to stop the bot"
    echo ""
    
    # Run the bot
    cargo run --release
else
    echo "❌ Build failed!"
    exit 1
fi
