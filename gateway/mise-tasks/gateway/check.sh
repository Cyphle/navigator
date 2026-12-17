#!/usr/bin/env bash
#MISE description="Check the gateway: format and clippy"
set -euo pipefail
cd "$(dirname "$0")/../.."  # gateway/
mise exec -- cargo fmt --check
mise exec -- cargo clippy --all-targets -- -D warnings
