# Credentials and the project id (SCW_DEFAULT_PROJECT_ID) come from the environment.
provider "scaleway" {
  region = "fr-par"
  zone   = "fr-par-1"
}

locals {
  tags = ["navigator", "terraform", "02-kubernetes"]
}

# Nothing is allowed in on the public interface, so no NodePort is open to the internet. Scaleway
# security groups filter the public interface only, not the private network: the load balancer
# must reach Traefik over the private network (to be confirmed by the ingress task).
resource "scaleway_instance_security_group" "nodes" {
  name                    = "navigator-nodes"
  zone                    = "fr-par-1"
  stateful                = true
  inbound_default_policy  = "drop"
  outbound_default_policy = "accept"
  tags                    = local.tags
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
  tags        = local.tags

  security_group_id = scaleway_instance_security_group.nodes.id

  root_volume_size_in_gb = 50
}
