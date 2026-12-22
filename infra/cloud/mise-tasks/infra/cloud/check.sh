#!/usr/bin/env bash
#MISE description="Static checks of every Terraform leaf under infra/cloud (no credentials)"
set -euo pipefail
cd "$(dirname "$0")/../../.."  # infra/cloud
cloud=$PWD
infra=$(cd .. && pwd)

# Pinned tools of infra/cloud/mise.toml. Resolved to their paths, then run directly: the tools
# never get the environment mise would load from ../.env, so no credential reaches them.
terraform=$(mise which terraform)
tflint=$(mise which tflint)
shellcheck=$(mise which shellcheck)

data_dir=$(mktemp -d)  # TF_DATA_DIR: nothing is written in the tree
trap 'rm -rf "$data_dir"' EXIT
export TF_DATA_DIR=$data_dir TF_IN_AUTOMATION=1

failures=0
fail() { echo "FAIL: $*" >&2; failures=$((failures + 1)); }

# Leaves: folders holding *.tf, .terraform/ excluded.
leaves=()
while IFS= read -r dir; do leaves+=("${dir#./}"); done < <(
  find . -name .terraform -prune -o -name '*.tf' -print | sed 's|/[^/]*$||' | sort -u
)
if [ "${#leaves[@]}" -eq 0 ]; then
  echo "FAIL: no Terraform leaf found under infra/cloud: a check that checks nothing is not green." >&2
  exit 1
fi

pinned='"=? ?[0-9]+\.[0-9]+\.[0-9]+"'  # exact version, optionally with a leading "="

for leaf in "${leaves[@]}"; do
  echo "== $leaf"
  tf=("$leaf"/*.tf)

  "$terraform" -chdir="$leaf" fmt -check -diff || fail "$leaf: terraform fmt"
  if "$terraform" -chdir="$leaf" init -backend=false -input=false -no-color >/dev/null; then
    "$terraform" -chdir="$leaf" validate -no-color || fail "$leaf: terraform validate"
  else
    fail "$leaf: terraform init -backend=false"
  fi
  "$tflint" --config="$cloud/.tflint.hcl" --chdir="$leaf" || fail "$leaf: tflint"

  # Pins: terraform and every provider, exact.
  grep -Eq '^[[:space:]]*required_version[[:space:]]*=' "${tf[@]}" || fail "$leaf: no required_version"
  # Versions in required_providers blocks (a resource attribute named version is not a pin).
  versions=$(awk '
    /required_providers[[:space:]]*\{/ { inrp = 1; depth = 0 }
    inrp { print; n = gsub(/\{/, "{"); m = gsub(/\}/, "}"); depth += n - m; if (depth <= 0) inrp = 0 }
  ' "${tf[@]}" | grep -E '^[[:space:]]*version[[:space:]]*=' || true)
  [ -n "$versions" ] || fail "$leaf: no provider version"
  while IFS= read -r line; do
    [[ $line =~ =[[:space:]]*$pinned ]] || fail "$leaf: version not pinned exactly: $line"
  done < <({ grep -hE '^[[:space:]]*required_version[[:space:]]*=' "${tf[@]}" || true; echo "$versions"; })

  # Backend: bucket and key (the leaf path plus .tfstate).
  grep -Eq "^[[:space:]]*bucket[[:space:]]*=[[:space:]]*\"navigator-tf-state\"" "${tf[@]}" \
    || fail "$leaf: backend bucket is not navigator-tf-state"
  grep -Eq "^[[:space:]]*key[[:space:]]*=[[:space:]]*\"$leaf.tfstate\"" "${tf[@]}" \
    || fail "$leaf: backend key is not $leaf.tfstate"

  # Lock file: present and tracked.
  if [ ! -f "$leaf/.terraform.lock.hcl" ]; then
    fail "$leaf: no .terraform.lock.hcl"
  else
    git ls-files --error-unmatch "$leaf/.terraform.lock.hcl" >/dev/null 2>&1 \
      || fail "$leaf: .terraform.lock.hcl not tracked by git"
  fi
done

# Repo-wide, under infra/ only.
echo "== infra/"
sh_files=()
while IFS= read -r f; do sh_files+=("$f"); done < <(find "$infra" -name '*.sh' -not -path '*/.terraform/*')
if [ "${#sh_files[@]}" -gt 0 ]; then
  "$shellcheck" "${sh_files[@]}" || fail "shellcheck"
fi

bad=$(git ls-files -- "$infra" | grep -E '(^|/)(\.env|[^/]*\.tfstate[^/]*|\.terraform)(/|$)' | grep -v '\.env\.example$' || true)
[ -z "$bad" ] || fail "tracked file that must not be: $bad"

if domain=$(grep -rnE '^[[:space:]]*resource[[:space:]]+"scaleway_domain_' --include='*.tf' . | grep -v '"scaleway_domain_record"'); then
  fail "only scaleway_domain_record may be managed (not the zone or the registration): $domain"
fi

if [ "$failures" -gt 0 ]; then
  echo "infra:cloud:check: $failures failure(s)" >&2
  exit 1
fi
echo "infra:cloud:check: OK (${#leaves[@]} leaves)"
