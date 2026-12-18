output "lb_ip_address" {
  description = "Reserved load balancer IP: the A record `app` points at it."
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

output "app_fqdn" {
  description = "Fully qualified name of the A record."
  value       = scaleway_domain_record.app.fqdn
}
