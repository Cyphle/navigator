output "lb_ip_address" {
  description = "Reserved load balancer IP: the DNS A record points at it."
  value       = scaleway_lb_ip.main.ip_address
}

output "lb_ip_id" {
  description = "Id of the reserved load balancer IP."
  value       = scaleway_lb_ip.main.id
}

output "private_network_id" {
  description = "Id of the private network."
  value       = scaleway_vpc_private_network.main.id
}
