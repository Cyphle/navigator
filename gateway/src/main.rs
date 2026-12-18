mod config;
mod forwarding;
mod technical;

use std::time::Duration;

use actix_web::{App, HttpServer, web};
use forwarding::{Forwarder, forward};
use technical::{get_liveness, get_readiness};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = config::load_from_env()
        .map_err(|error| std::io::Error::other(format!("invalid configuration: {error}")))?;

    println!(
        "gateway listening on {}:{}",
        config.server.host, config.server.port
    );
    let base_url = config.navigator.url.clone();
    let body_limit_bytes = config.server.body_limit_bytes;
    let timeout = Duration::from_secs(config.navigator.upstream_timeout_seconds);
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(Forwarder::new(
                base_url.clone(),
                body_limit_bytes,
                timeout,
            )))
            .service(get_liveness)
            .service(get_readiness)
            .default_service(web::to(forward))
    })
    .bind((config.server.host.as_str(), config.server.port))?
    .run()
    .await
}
