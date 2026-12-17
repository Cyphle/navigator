#!/usr/bin/env bash
#MISE description="Install the front dependencies (pnpm, frozen lockfile)"
set -euo pipefail
cd "$(dirname "$0")/../.."  # front/
mise exec -- pnpm install --frozen-lockfile
