// backend/src/main.rs
use axum::{Json, Router, extract, routing};
use std::{collections::HashSet, sync};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let appstate = init_appstate();
    let app = Router::new()
        .route("/api/accounts", routing::get(get_accounts))
        .route("/api/accounts", routing::post(add_account))
        .with_state(appstate)
        .layer(CorsLayer::permissive()); // フロントエンド(port 8080)からのアクセスを許可！

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Backend listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

fn init_appstate() -> sync::Arc<shared::AppState> {
    let appstate = shared::AppState {
        account_names: std::sync::RwLock::new(shared::AccountNames {
            names: HashSet::new(),
        }),
    };

    sync::Arc::new(appstate)
}

async fn get_accounts(
    extract::State(state): extract::State<sync::Arc<shared::AppState>>,
) -> Json<shared::AccountNames> {
    let account_names = state.account_names.read().unwrap();
    Json(account_names.clone())
}

async fn add_account(
    extract::State(state): extract::State<sync::Arc<shared::AppState>>,
    Json(new_name): Json<String>,
) -> &'static str {
    if new_name.trim().is_empty() {
        return "Account name cannot be empty";
    }

    let mut account_names = state.account_names.write().unwrap();
    if account_names.names.insert(new_name) {
        "Account added successfully"
    } else {
        "Account already exists"
    }
}
