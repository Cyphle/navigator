# infra/cloud

> The Scaleway side of the infra: Terraform leaves, plus the manual scripts in `../local-to-cloud/`.
> Read it before the first cloud command: prerequisites, credentials, state bucket, layout.
> Architecture: ADR-2 (`docs/adr/`).

## Prerequisites

- mise, then in `infra/cloud` (and `infra/local-to-cloud`): `mise trust` and `mise install`. They pin
  `terraform`, `tflint`, `shellcheck`, `kubectl`, `helm`, `kustomize` to exact versions. The two
  `mise.toml` files carry the same pins: change both together. The local tasks (`infra:up`...)
  do not get these tools.
- A Scaleway **project**, created by hand.
- The DNS zone `one-navigator.fr` on Scaleway (Domains and DNS), created by hand. Terraform manages
  only its records, never the zone or the domain.
- A Scaleway **API key** of the organization Owner, or of a user with IAMManager on the
  organization (`03-registry` creates IAM applications, policies and keys, which are organization
  resources) plus full access to the project's products (VPC, Load Balancer, DNS, Registry, Secret
  Manager, Object Storage): set an expiry, and never type it on a command line (shell history):
  edit the file instead.

## Checks

`mise run infra:cloud:check` (from anywhere in the repo, no credentials, needs network for the
providers): static checks of every leaf found under `infra/cloud` (fmt, validate, tflint, exact
version pins, backend bucket and key, tracked lock file) and of `infra/` (shellcheck, no tracked
secret or state, only `scaleway_domain_record` among the domain resources). It fails when it finds
no leaf. Unlike `infra:up`/`infra:down`, it gets the pinned tools (it resolves them from
`infra/cloud/mise.toml`, without loading `../.env`).

## Credentials

One gitignored file, `infra/.env`, shared by `infra/cloud` and `infra/local-to-cloud` (one key, one
place). Each folder's `mise.toml` loads `../.env` (`redact = true`, not required: a fresh clone
without it works). The root and `infra/local` do not load it, so the local tasks never see it.

```
cp infra/.env.example infra/.env && chmod 600 infra/.env   # then fill it in
```

- `SCW_*`: the Scaleway provider, the CLI and `docker login` for manual pushes.
- `AWS_*`: the same key, for the Terraform S3 state backend only.
- Do not run `infra:up`, `infra:down` or `infra:reset` from `infra/cloud` or `infra/local-to-cloud`:
  they would inherit the key.
- `mise env` prints values in clear (meant for `eval`): do not paste its output.

## State bucket

Created by hand, once, in the Scaleway console: Object Storage, region `fr-par`, **private**,
**versioning on**. Name: `navigator-tf-state`. One state file per leaf, keyed by the leaf path plus
`.tfstate` (`key = "01-vpc.tfstate"`). The S3 backend on Scaleway needs
`endpoints = { s3 = "https://s3.fr-par.scw.cloud" }`, `use_path_style = true` and the flags
`skip_credentials_validation`, `skip_region_validation`, `skip_requesting_account_id`,
`skip_s3_checksum`. The backend block in `01-vpc/versions.tf` is the reference for the other
leaves.

**No state locking** (no `use_lockfile`): one developer, never two applies at once. Revisit when a
second person or a CI applies.

## Layout

One folder per layer, applied in order, one Terraform state each:
`01-vpc/`, `02-kubernetes/`, `03-registry/`... (added by their tickets). `02-kubernetes/` holds
two leaves, applied in order: `01-control-plane/` (cluster) then `02-node-pool/` (the single node);
their state keys are `02-kubernetes/01-control-plane.tfstate` and
`02-kubernetes/02-node-pool.tfstate`. Each leaf commits its `.terraform.lock.hcl`, locked for macOS Apple silicon and Linux amd64:
`terraform providers lock -platform=darwin_arm64 -platform=linux_amd64`. Never committed
(`infra/.gitignore`): `*.tfstate*`, `.terraform/`, the kubeconfig file.
Every `terraform apply` is run and confirmed by a human.

The load balancer IP of `01-vpc` has `prevent_destroy` (the DNS A record points at it): a
`terraform destroy` of that leaf fails until the lifecycle block is removed by hand. Same for the
namespace of `03-registry` (it holds the images pushed by hand).

## Kubeconfig

`01-control-plane` publishes the administrator kubeconfig in Secret Manager (`navigator-kubeconfig`)
and as a sensitive output. To use kubectl and helm from your machine, from `infra/local-to-cloud`:
`mise exec -- ./kubeconfig.sh` writes `infra/kubeconfig` (gitignored, mode 600), then
`export KUBECONFIG=<repo>/infra/kubeconfig` (the script prints it). The API server has no ACL.
Both copies (secret and output) only change on an apply of `01-control-plane`: after a reset of the
admin token, re-apply it, then rerun the script.

The node's security group (`02-node-pool`) drops all inbound traffic on the public interface, so no
NodePort is open to the internet. Scaleway security groups do not filter the private network.

## Registry

`03-registry` is a private registry namespace plus a read-only pull key (IAM application, policy
`ContainerRegistryReadOnly` on the project only), stored in Secret Manager as `registry-pull`
(`username` `nologin`, `password` the key). There is no push key yet: images are pushed by hand with
your own key (`infra/.env` loaded):

```
cd infra/cloud/03-registry
mise exec -- terraform init   # once in this leaf
mise exec -- terraform output -raw registry_endpoint   # rg.fr-par.scw.cloud/navigator
mise exec -- sh -c 'echo "$SCW_SECRET_KEY" | docker login rg.fr-par.scw.cloud -u nologin --password-stdin'
docker push rg.fr-par.scw.cloud/navigator/<image>:<tag>
```
