mod config;

use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    let settings = config::load_from_env()?;
    let server = settings.server;
    HttpServer::new(App::new)
        .bind((server.host, server.port))?
        .run()
        .await?;
    Ok(())
}
