#!/bin/bash

# Navigate to the bot directory
cd /Users/rayhaandanish/solana-mev-bot

# Function to restart the bot if it crashes
while true; do
    echo "Starting MEV bot..."
    cargo run
    
    echo "Bot stopped. Restarting in 5 seconds..."
    sleep 5
done
