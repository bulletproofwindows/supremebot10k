# 🤖 MEV Bot Webhook Guide

## Overview
The MEV bot now uses **webhook mode** instead of polling, making it much more efficient and focused on MEV operations.

## 🚀 Quick Start

### 1. Setup Environment
```bash
# Copy environment template
cp .env.example .env

# Edit with your settings
nano .env
```

### 2. Configure Telegram Webhook
```bash
# Make script executable
chmod +x setup_webhook.sh

# Run setup (update WEBHOOK_URL in script first)
./setup_webhook.sh
```

### 3. Start the Bot
```bash
# Run the bot
./run_webhook_bot.sh
```

## 🌐 Webhook Configuration

### For Local Development:
- Bot runs on `http://localhost:3000/webhook`
- Use ngrok for external access: `ngrok http 3000`
- Update `WEBHOOK_URL` in `setup_webhook.sh`

### For Production:
- Deploy to server with public IP
- Use HTTPS (required by Telegram)
- Update webhook URL to your domain

## 📱 Telegram Commands

| Command | Description |
|---------|-------------|
| `/help` | Show all commands |
| `/stats` | Live trading statistics |
| `/balance` | Check wallet balance |
| `/set_slippage <value>` | Set slippage (0.01-0.10) |
| `/set_tip <value>` | Set tip amount in SOL |
| `/pause` | Pause trading |
| `/resume` | Resume trading |

## 🔧 Advantages of Webhook Mode

### ✅ Benefits:
- **Real-time responsiveness** - Instant command processing
- **No conflicts** - No "multiple instances" errors
- **Better performance** - No constant polling
- **More reliable** - No rate limiting issues
- **Cleaner code** - Focus on MEV operations

### 🎯 MEV Focus:
- Bot dedicates resources to front-running
- Faster transaction detection
- Better opportunity capture
- Reduced latency

## 🛠️ Technical Details

### Webhook Server:
- **Port**: 3000 (configurable)
- **Endpoint**: `/webhook`
- **Framework**: Axum (async Rust)
- **Authentication**: Chat ID verification

### Security:
- Only authorized chat ID can send commands
- Webhook validation
- Instance ID tracking

## 🚨 Troubleshooting

### Webhook Not Working:
1. Check if webhook is set: `curl https://api.telegram.org/bot<TOKEN>/getWebhookInfo`
2. Verify HTTPS (required by Telegram)
3. Check server logs for errors

### Bot Not Responding:
1. Verify chat ID in `.env`
2. Check webhook server is running
3. Test with `/help` command

## 📊 Monitoring

The bot provides real-time notifications:
- 🎯 Opportunity detection
- 💰 Trade execution
- 📊 Statistics updates
- ⚠️ Error alerts

## 🔄 Migration from Polling

If you were using the old polling mode:
1. Stop old bot instances
2. Set up webhook (see above)
3. Start new webhook bot
4. Test with `/help`

## 🎯 Next Steps

1. **Deploy to production server**
2. **Set up HTTPS certificate**
3. **Configure monitoring**
4. **Test MEV strategies**

---

**The bot is now optimized for MEV operations with webhook-based Telegram integration! 🚀**
