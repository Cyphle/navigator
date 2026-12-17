#!/usr/bin/env bash
#MISE description="Run navigator's tests"
set -euo pipefail
cd "$(dirname "$0")/../.."  # navigator/
mise exec -- cargo test
