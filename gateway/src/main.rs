mod config;

use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = config::load_from_env()
        .map_err(|error| std::io::Error::other(format!("invalid configuration: {error}")))?;

    println!(
        "gateway listening on {}:{}",
        config.server.host, config.server.port
    );
    HttpServer::new(App::new)
        .bind((config.server.host.as_str(), config.server.port))?
        .run()
        .await
}
