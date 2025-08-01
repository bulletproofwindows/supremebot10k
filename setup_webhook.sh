#!/bin/bash

# Setup script for MEV Bot with Telegram Webhook

echo "🤖 Setting up MEV Bot with Telegram Webhook..."

# Check if .env file exists
if [ ! -f .env ]; then
    echo "❌ .env file not found. Please create one based on .env.example"
    exit 1
fi

# Load environment variables
source .env

echo "📱 Setting up Telegram webhook..."

# Set webhook URL (replace with your actual domain/IP)
WEBHOOK_URL="https://your-domain.com/webhook"

# Set webhook using Telegram API
curl -X POST "https://api.telegram.org/bot${TELEGRAM_BOT_TOKEN}/setWebhook" \
     -H "Content-Type: application/json" \
     -d "{\"url\": \"${WEBHOOK_URL}\", \"allowed_updates\": [\"message\"]}"

echo ""
echo "✅ Webhook setup complete!"
echo "🌐 Webhook URL: ${WEBHOOK_URL}"
echo ""
echo "🚀 To start the bot, run:"
echo "   cargo run"
echo ""
echo "📱 Send /help to your bot to see available commands"
