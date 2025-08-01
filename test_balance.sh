#!/bin/bash

# Test the balance command
echo "🧪 Testing balance command..."

# Load environment variables
source .env

# Send a test message to trigger balance check
curl -s -X POST "https://api.telegram.org/bot${TELEGRAM_BOT_TOKEN}/sendMessage" \
  -H "Content-Type: application/json" \
  -d "{
    \"chat_id\": \"${TELEGRAM_CHAT_ID}\",
    \"text\": \"/balance\"
  }"

echo "📱 Balance command sent! Check your Telegram for the response." 