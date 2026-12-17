//! A WireMock container standing in for navigator: stub mappings are registered and the requests
//! it received are read back through WireMock's admin API.

use awc::Client;
use serde_json::{Value, json};
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, GenericImage};

const WIREMOCK_PORT: u16 = 8080;

pub(crate) struct WireMockNavigator {
    // Held for its lifetime: the container is removed when dropped.
    _container: ContainerAsync<GenericImage>,
    url: String,
}

impl WireMockNavigator {
    pub(crate) async fn start() -> Self {
        let container = GenericImage::new("wiremock/wiremock", "3.13.1")
            .with_exposed_port(WIREMOCK_PORT.tcp())
            // The banner's last line, printed once the server listens; tied to the pinned image.
            .with_wait_for(WaitFor::message_on_stdout("extensions:"))
            .start()
            .await
            .expect("WireMock container starts (is Docker running?)");
        let port = container
            .get_host_port_ipv4(WIREMOCK_PORT)
            .await
            .expect("WireMock port is mapped");
        Self {
            _container: container,
            url: format!("http://127.0.0.1:{port}"),
        }
    }

    pub(crate) fn url(&self) -> &str {
        &self.url
    }

    /// Answers `GET path` with `status` and a JSON `body`.
    pub(crate) async fn stub_get(&self, path: &str, status: u16, body: &str) {
        let mapping = json!({
            "request": { "method": "GET", "urlPath": path },
            "response": {
                "status": status,
                "headers": { "Content-Type": "application/json" },
                "body": body
            }
        });
        let response = Client::default()
            .post(format!("{}/__admin/mappings", self.url))
            .send_json(&mapping)
            .await
            .expect("mapping is registered");
        assert_eq!(response.status().as_u16(), 201, "mapping is created");
    }

    /// The paths (with query) of the requests WireMock received, in order.
    pub(crate) async fn received_paths(&self) -> Vec<String> {
        let mut response = Client::default()
            .get(format!("{}/__admin/requests", self.url))
            .send()
            .await
            .expect("journal is readable");
        let journal: Value = response.json().await.expect("journal is JSON");
        let mut paths: Vec<String> = journal["requests"]
            .as_array()
            .expect("journal lists requests")
            .iter()
            .map(|entry| entry["request"]["url"].as_str().unwrap().to_owned())
            .collect();
        // WireMock lists the most recent request first.
        paths.reverse();
        paths
    }
}
