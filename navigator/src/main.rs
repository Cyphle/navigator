mod config;
mod technical;

use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    let config = config::load_from_env()?;
    let server = config.server;
    HttpServer::new(|| App::new().service(technical::hello))
        .bind((server.host, server.port))?
        .run()
        .await?;
    Ok(())
}
