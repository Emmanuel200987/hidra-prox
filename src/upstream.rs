use axum::{routing::get, Router};
use std::net::SocketAddr;

pub async fn run() {
    let app = Router::new().route("/hello", get(|| async { "hello from upstream" }));
    let addr: SocketAddr = "127.0.0.1:9001".parse().expect("invalid upstream address");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind upstream address");
    axum::serve(listener, app)
        .await
        .expect("upstream server failed");
}
