#!/usr/bin/env bash
#MISE description="Fetch the gateway toolchain and dependencies"
set -euo pipefail
cd "$(dirname "$0")/../.."  # gateway/
mise install
mise exec -- cargo fetch
