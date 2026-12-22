#!/usr/bin/env bash
# Writes the cluster's kubeconfig to infra/kubeconfig (gitignored), read from the state of
# infra/cloud/02-kubernetes/01-control-plane. Needs terraform and the credentials of infra/.env:
# run it as `mise exec -- ./kubeconfig.sh` from infra/local-to-cloud.
# Then: export KUBECONFIG="$PWD/infra/kubeconfig" (from the repo root); kubectl get nodes.
set -euo pipefail

infra_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
leaf="$infra_dir/cloud/02-kubernetes/01-control-plane"
target="$infra_dir/kubeconfig"

terraform -chdir="$leaf" init -input=false >/dev/null

# An interrupted run leaves no credentials file behind.
trap 'rm -f "$target.tmp"' EXIT

# umask first: the file holds the administrator's credentials, never readable by others.
umask 077
terraform -chdir="$leaf" output -raw kubeconfig >"$target.tmp"
mv "$target.tmp" "$target"
echo "Kubeconfig written to $target. Use it with:"
echo "export KUBECONFIG=\"$target\""
