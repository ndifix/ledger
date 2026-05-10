use std::sync;

use axum::{Json, extract, http::StatusCode};

pub async fn get_accounts(
    extract::State(backend_state): extract::State<sync::Arc<crate::BackendState>>,
) -> Json<shared::AccountNames> {
    let account_names = backend_state.shared.account_names.read().unwrap();
    Json(account_names.clone())
}

pub async fn add_account(
    extract::State(backend_state): extract::State<sync::Arc<crate::BackendState>>,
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
    let query = format!("INSERT INTO accounts (name) VALUES ('{}')", new_name.replace("'", "''"));
    if sqlx::query(&query)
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
