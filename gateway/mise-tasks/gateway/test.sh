#!/usr/bin/env bash
#MISE description="Run the gateway tests"
set -euo pipefail
cd "$(dirname "$0")/../.."  # gateway/
mise exec -- cargo test
