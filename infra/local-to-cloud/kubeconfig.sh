#!/usr/bin/env bash
# Writes the cluster's kubeconfig to infra/kubeconfig (gitignored), read from the state of
# infra/cloud/02-kubernetes/01-control-plane. Needs the credentials of infra/.env (run through mise).
# Then: export KUBECONFIG="$PWD/infra/kubeconfig" (from the repo root); kubectl get nodes.
set -euo pipefail

infra_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
leaf="$infra_dir/cloud/02-kubernetes/01-control-plane"
target="$infra_dir/kubeconfig"

terraform -chdir="$leaf" init -input=false >/dev/null

# umask first: the file holds the administrator's credentials, never readable by others.
umask 077
terraform -chdir="$leaf" output -raw kubeconfig >"$target.tmp"
mv "$target.tmp" "$target"
echo "Kubeconfig written to $target"
