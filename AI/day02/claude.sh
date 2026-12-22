#!/usr/bin/env bash

export ANTHROPIC_BASE_URL="http://localhost:8000"   # use your server's actual base URL
export ANTHROPIC_AUTH_TOKEN="1234"                  # use the value your server expects
export ANTHROPIC_MODEL="localweights/Qwen4-35B-A3B-MTP-IMAT-IQ4_XS-Q8nextn-GGUF"
caffeinate screen -dmS tunnel ssh -L8000:localhost:8000 saturne.local &
claude --model "$ANTHROPIC_MODEL"

