#!/usr/bin/env bash
#MISE description="Start the shared local infra (Postgres, Keycloak) and wait until healthy"
set -euo pipefail
cd "$(dirname "$0")/../.."  # infra/local, where docker-compose.yml is
if ! docker info >/dev/null 2>&1; then
  echo "Docker daemon is not running: start Docker (Docker Desktop, OrbStack, colima...) and retry." >&2
  exit 1
fi
docker compose up -d --wait --wait-timeout 300
