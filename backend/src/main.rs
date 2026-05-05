// backend/src/main.rs
use axum::{Json, Router, extract, http::StatusCode, routing};
use backend::initialization;
use sqlx;
use std::sync;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let db_url = "sqlite:ledger.db?mode=rwc";
    let backend_state = tokio::join!(initialization::init_appstate(db_url)).0;
    let app = Router::new()
        .route("/api/accounts", routing::get(get_accounts))
        .route("/api/accounts", routing::post(add_account))
        .with_state(backend_state)
        .layer(CorsLayer::permissive()); // フロントエンド(port 8080)からのアクセスを許可！

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Backend listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn get_accounts(
    extract::State(backend_state): extract::State<sync::Arc<backend::BackendState>>,
) -> Json<shared::AccountNames> {
    let account_names = backend_state.shared.account_names.read().unwrap();
    Json(account_names.clone())
}

async fn add_account(
    extract::State(backend_state): extract::State<sync::Arc<backend::BackendState>>,
    Json(new_name): Json<String>,
) -> StatusCode {
    if new_name.trim().is_empty() {
        return StatusCode::OK;
    }
    if backend_state
        .shared
        .account_names
        .read()
        .unwrap()
        .names
        .iter()
        .any(|name| *name == new_name)
    {
        return StatusCode::OK;
    }

    if backend_state
        .shared
        .account_names
        .read()
        .unwrap()
        .names
        .contains(&new_name)
    {
        return StatusCode::OK;
    }

    // Save to database
    if sqlx::query!("INSERT INTO accounts (name) VALUES (?)", new_name)
        .execute(&backend_state.db)
        .await
        .is_ok()
    {
        // Update in-memory cache
        let mut cache = backend_state.shared.account_names.write().unwrap();
        cache.names.push(new_name);
        cache.names.sort();
        StatusCode::CREATED
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    }
}
