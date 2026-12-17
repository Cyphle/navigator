mod boundedcontexts;
mod config;

use std::time::Duration;

use actix_web::{App, HttpServer, web};
use boundedcontexts::forwarding::infra::http::{ForwardConfig, forward};
use boundedcontexts::forwarding::infra::navigator::AwcNavigator;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = config::load_from_env()
        .map_err(|error| std::io::Error::other(format!("invalid configuration: {error}")))?;

    println!(
        "gateway listening on {}:{}",
        config.server.host, config.server.port
    );
    let forward_config = web::Data::new(ForwardConfig {
        base_url: config.navigator.url.clone(),
        body_limit_bytes: config.server.body_limit_bytes,
    });
    let navigator_timeout = Duration::from_secs(config.navigator.upstream_timeout_seconds);
    HttpServer::new(move || {
        App::new()
            .app_data(forward_config.clone())
            .app_data(web::Data::new(AwcNavigator {
                client: awc::Client::default(),
                timeout: navigator_timeout,
            }))
            .default_service(web::to(forward))
    })
    .bind((config.server.host.as_str(), config.server.port))?
    .run()
    .await
}
