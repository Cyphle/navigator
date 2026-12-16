#!/usr/bin/env bash
# Stop the shared local infra, keeping the data volumes.
set -euo pipefail
cd "$(dirname "$0")"
docker compose down
