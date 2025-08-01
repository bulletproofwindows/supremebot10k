#!/bin/bash

echo "🧪 Testing Telegram integration..."

# Load environment variables
source .env

# Test sending a message via curl
MESSAGE="🚨 **MEV Bot Test Message**

✅ Telegram integration is working!
🤖 Bot is ready for commands
📊 Use /stats to see trading data
⏸️ Use /pause to pause trading
▶️ Use /resume to resume trading
⚙️ Use /set_slippage 0.08 to set slippage
💰 Use /set_tip 150000 to set tip
❓ Use /help for all commands"

curl -s -X POST \
  "https://api.telegram.org/bot${TELEGRAM_BOT_TOKEN}/sendMessage" \
  -H "Content-Type: application/json" \
  -d "{
    \"chat_id\": \"${TELEGRAM_CHAT_ID}\",
    \"text\": \"${MESSAGE}\",
    \"parse_mode\": \"Markdown\"
  }" | jq '.'

echo "📱 Check your Telegram for the test message!" 