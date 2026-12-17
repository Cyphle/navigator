#!/usr/bin/env bash
#MISE description="Run navigator locally (profile local, 127.0.0.1:8081)"
set -euo pipefail
cd "$(dirname "$0")/../.."  # navigator/
APP_PROFILE=local mise exec -- cargo run
