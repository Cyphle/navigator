#!/usr/bin/env bash
# Stop the shared local infra and remove its data volumes.
set -euo pipefail
cd "$(dirname "$0")"
docker compose down --volumes
