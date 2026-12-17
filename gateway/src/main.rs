mod config;

use std::path::Path;

use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let profile = std::env::var(config::PROFILE_ENV_VAR).ok();
    let config_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("config");
    let settings = config::load(&config_dir, profile.as_deref())
        .map_err(|error| std::io::Error::other(format!("invalid configuration: {error}")))?;

    println!(
        "gateway listening on {}:{}",
        settings.server.host, settings.server.port
    );
    HttpServer::new(App::new)
        .bind((settings.server.host.as_str(), settings.server.port))?
        .run()
        .await
}
