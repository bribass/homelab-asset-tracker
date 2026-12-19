use axum::{Router, routing::get};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "Hello, world!\n" }));
    let bind_addr = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(bind_addr).await.unwrap();
    println!("Listening on {bind_addr}");
    axum::serve(listener, app).await.unwrap();
}
