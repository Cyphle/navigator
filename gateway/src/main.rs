mod config;

use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let settings = config::load_from_env()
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
