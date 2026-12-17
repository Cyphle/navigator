mod boundedcontexts;
mod config;

use std::time::Duration;

use actix_web::{App, HttpServer, web};
use boundedcontexts::forwarding::infra::http::{Navigator, forward};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = config::load_from_env()
        .map_err(|error| std::io::Error::other(format!("invalid configuration: {error}")))?;

    println!(
        "gateway listening on {}:{}",
        config.server.host, config.server.port
    );
    let navigator = web::Data::new(Navigator {
        base_url: config.navigator.url.clone(),
        timeout: Duration::from_secs(config.navigator.upstream_timeout_seconds),
    });
    let body_limit_bytes = config.server.body_limit_bytes;
    HttpServer::new(move || {
        App::new()
            .app_data(navigator.clone())
            .app_data(web::Data::new(awc::Client::default()))
            .app_data(web::PayloadConfig::new(body_limit_bytes))
            .default_service(web::to(forward))
    })
    .bind((config.server.host.as_str(), config.server.port))?
    .run()
    .await
}
