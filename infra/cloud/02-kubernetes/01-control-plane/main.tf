# Credentials and the project id (SCW_DEFAULT_PROJECT_ID) come from the environment.
provider "scaleway" {
  region = "fr-par"
  zone   = "fr-par-1"
}

locals {
  tags = ["navigator", "terraform", "02-kubernetes"]
}

# Cilium enforces the NetworkPolicies of the applications. The API server has no ACL: it is
# protected by the kubeconfig's credentials only (a CI runner's IP is not fixed).
resource "scaleway_k8s_cluster" "main" {
  name    = "navigator"
  type    = "kapsule"
  version = var.kubernetes_version
  cni     = "cilium"
  tags    = local.tags

  private_network_id = data.scaleway_vpc_private_network.main.id

  # True could delete the private network, which 01-vpc owns.
  delete_additional_resources = false

  # Minor versions only: the provider then requires the version to be given as `major.minor`.
  auto_upgrade {
    enable                        = true
    maintenance_window_start_hour = 3
    maintenance_window_day        = "sunday"
  }
}

# The kubeconfig is the cluster administrator's: it is a secret, and only the human's key reads it.
resource "scaleway_secret" "kubeconfig" {
  name        = "navigator-kubeconfig"
  description = "Administrator kubeconfig of the Kapsule cluster `navigator`."
  tags        = local.tags
}

resource "scaleway_secret_version" "kubeconfig" {
  secret_id = scaleway_secret.kubeconfig.id
  data      = scaleway_k8s_cluster.main.kubeconfig[0].config_file
}
