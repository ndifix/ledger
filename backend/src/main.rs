// backend/src/main.rs
use axum::{Json, Router, extract, routing::get};
use std::{collections::HashSet, sync};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let appstate = init_appstate();
    let app = Router::new()
        .route("/api/accounts", get(get_accounts))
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

    {
        let mut names = appstate.account_names.write().unwrap();
        names.names.insert("食費".to_string());
        names.names.insert("趣味".to_string());
        names.names.insert("家賃".to_string());
        names.names.insert("光熱費".to_string());
    }
    sync::Arc::new(appstate)
}

async fn get_accounts(
    extract::State(state): extract::State<sync::Arc<shared::AppState>>,
) -> Json<shared::AccountNames> {
    let account_names = state.account_names.read().unwrap();
    Json(account_names.clone())
}
