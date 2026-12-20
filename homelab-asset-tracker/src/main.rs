use axum::{Router, routing::get};
mod config;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Load configuration
    let config = config::load()?;
    // Start logging
    config.init_logging()?;

    // Bring up the server
    let app = Router::new()
        .route("/", get(|| async { "Hello, world!\n" }));
    let bind_addr = config.bind_addr;
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    tracing::info!("listening for connections on {addr}", addr = &bind_addr);
    axum::serve(listener, app).await?;
    Ok(())
}
