#!/usr/bin/env bash
#MISE description="Stop the shared local infra, keeping the data volumes"
set -euo pipefail
cd "$(dirname "$0")/../.."  # infra/local, where docker-compose.yml is
docker compose down
