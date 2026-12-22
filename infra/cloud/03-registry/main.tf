# Credentials and the project id (SCW_DEFAULT_PROJECT_ID) come from the environment.
provider "scaleway" {
  region = "fr-par"
  zone   = "fr-par-1"
}

# The project the provider works in, read for its organization.
data "scaleway_account_project" "main" {}

locals {
  tags = ["navigator", "terraform", "03-registry"]
}

resource "scaleway_registry_namespace" "main" {
  name      = "navigator"
  region    = "fr-par"
  is_public = false
}

# The application the cluster pulls the images with: read-only, on this project only.
resource "scaleway_iam_application" "registry_pull" {
  name            = "navigator-registry-pull"
  organization_id = data.scaleway_account_project.main.organization_id
  tags            = local.tags
}

resource "scaleway_iam_policy" "registry_pull" {
  name            = "navigator-registry-pull"
  organization_id = data.scaleway_account_project.main.organization_id
  application_id  = scaleway_iam_application.registry_pull.id
  tags            = local.tags

  rule {
    project_ids          = [data.scaleway_account_project.main.id]
    permission_set_names = ["ContainerRegistryReadOnly"]
  }
}

resource "scaleway_iam_api_key" "registry_pull" {
  application_id     = scaleway_iam_application.registry_pull.id
  default_project_id = data.scaleway_account_project.main.id
  description        = "Cluster pull of the images"
}

# The pull key, read from here by whoever creates the cluster's image pull secret.
resource "scaleway_secret" "registry_pull" {
  name = "registry-pull"
  tags = local.tags
}

resource "scaleway_secret_version" "registry_pull" {
  secret_id = scaleway_secret.registry_pull.id

  data = jsonencode({
    username = "nologin"
    password = scaleway_iam_api_key.registry_pull.secret_key
  })
}
