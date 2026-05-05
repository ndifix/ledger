// backend/src/main.rs
use axum::{Router, routing};
use backend::{api, initialization};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let db_url = "sqlite:ledger.db?mode=rwc";
    let backend_state = tokio::join!(initialization::init_appstate(db_url)).0;
    let app = Router::new()
        .route("/api/accounts", routing::get(api::account::get_accounts))
        .route("/api/accounts", routing::post(api::account::add_account))
        .with_state(backend_state)
        .layer(CorsLayer::permissive()); // フロントエンド(port 8080)からのアクセスを許可！

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Backend listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
