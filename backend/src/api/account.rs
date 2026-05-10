use std::sync;

use axum::{Json, extract, http::StatusCode};
use sqlx::Row;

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
        .entries
        .iter()
        .any(|entry| entry.name == new_name)
    {
        return StatusCode::OK;
    }

    // Save to database
    let query = format!(
        "INSERT INTO accounts (name) VALUES ('{}')",
        new_name.replace("'", "''")
    );
    if sqlx::query(&query).execute(&backend_state.db).await.is_ok() {
        let new_id = sqlx::query("SELECT last_insert_rowid() AS id")
            .fetch_one(&backend_state.db)
            .await
            .ok()
            .and_then(|row| row.try_get("id").ok())
            .unwrap();
        // Update in-memory cache
        let mut cache = backend_state.shared.account_names.write().unwrap();
        cache.entries.push(shared::AccountEntry {
            id: new_id,
            name: new_name.clone(),
        });
        cache.entries.sort_by_key(|entry| entry.id.clone());
        StatusCode::CREATED
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    }
}
