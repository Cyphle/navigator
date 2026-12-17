#!/usr/bin/env bash
#MISE description="Run the gateway with the local profile (127.0.0.1:8080)"
set -euo pipefail
cd "$(dirname "$0")/../.."  # gateway/
APP_PROFILE=local mise exec -- cargo run
