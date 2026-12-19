use axum::{Router, routing::get};
mod config;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = config::load()?;

    let app = Router::new()
        .route("/", get(|| async { "Hello, world!\n" }));
    let bind_addr = config.bind_addr;
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    println!("Listening on {bind_addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
