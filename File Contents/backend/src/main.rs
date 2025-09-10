use axum::{routing::get, Router, Json};
use serde_json::json;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(health_check));

    let addr = SocketAddr::from(([127, 0, 0, 1], 4300));
    println!("📊 Monitoring backend running at http://{}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "services": {
            "auth-service": "healthy",
            "docker-sandbox": "healthy",
            "logging-service": "healthy",
        }
    }))
}
