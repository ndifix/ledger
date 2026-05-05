// backend/src/main.rs
use axum::{Json, Router, routing::get};
use shared::AccountNames;
use std::collections::HashSet;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/accounts", get(get_accounts))
        .layer(CorsLayer::permissive()); // フロントエンド(port 8080)からのアクセスを許可！

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Backend listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn get_accounts() -> Json<AccountNames> {
    let mut names = HashSet::new();
    names.insert("食費".to_string());
    names.insert("趣味".to_string());
    names.insert("家賃".to_string());
    names.insert("光熱費".to_string());

    Json(AccountNames { names })
}
