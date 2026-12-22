# Owned by 01-vpc, read by its fixed name: do not rename it there.
data "scaleway_vpc_private_network" "main" {
  name = "navigator"
}
