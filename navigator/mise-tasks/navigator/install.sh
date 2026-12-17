#!/usr/bin/env bash
#MISE description="Install navigator's pinned toolchain"
set -euo pipefail
cd "$(dirname "$0")/../.."  # navigator/
mise install
