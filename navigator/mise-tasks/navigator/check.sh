#!/usr/bin/env bash
#MISE description="Check navigator: format and clippy"
set -euo pipefail
cd "$(dirname "$0")/../.."  # navigator/
mise exec -- cargo fmt --check
mise exec -- cargo clippy --all-targets -- -D warnings
