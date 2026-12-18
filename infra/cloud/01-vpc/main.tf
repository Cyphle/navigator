# Credentials and the project id (SCW_DEFAULT_PROJECT_ID) come from the environment.
provider "scaleway" {
  region = "fr-par"
  zone   = "fr-par-1"
}

locals {
  tags = ["navigator", "terraform", "01-vpc"]
}

resource "scaleway_vpc" "main" {
  name = "navigator"
  tags = local.tags
}

# The Kubernetes leaf reads this private network by its name `navigator`: do not rename.
resource "scaleway_vpc_private_network" "main" {
  name   = "navigator"
  vpc_id = scaleway_vpc.main.id
  tags   = local.tags

  # Kept clear of the Kapsule defaults (pods 100.64.0.0/15, services 10.32.0.0/20) so the
  # cluster can join this network without overlap.
  ipv4_subnet {
    subnet = "172.16.0.0/22"
  }
}

# The A record below points at this IP: destroying it would break the record.
resource "scaleway_lb_ip" "main" {
  zone = "fr-par-1"
  tags = local.tags

  lifecycle {
    prevent_destroy = true
  }
}

# Record only: the zone `one-navigator.fr` lives on Scaleway and was created by hand.
resource "scaleway_domain_record" "app" {
  dns_zone = "one-navigator.fr"
  name     = "app"
  type     = "A"
  data     = scaleway_lb_ip.main.ip_address
  ttl      = 300
}
