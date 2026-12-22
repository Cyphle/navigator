# Credentials and the project id (SCW_DEFAULT_PROJECT_ID) come from the environment.
provider "scaleway" {
  region = "fr-par"
  zone   = "fr-par-1"
}

# One node, same zone as the load balancer IP of 01-vpc. No autoscaling: the size is fixed.
resource "scaleway_k8s_pool" "default" {
  cluster_id  = data.scaleway_k8s_cluster.main.id
  name        = "navigator-default"
  node_type   = var.node_type
  zone        = "fr-par-1"
  size        = 1
  min_size    = 1
  max_size    = 1
  autoscaling = false
  autohealing = true
  tags        = ["navigator", "terraform", "02-kubernetes"]

  root_volume_size_in_gb = 50
}
