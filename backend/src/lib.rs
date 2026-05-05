use sqlx::sqlite;

pub mod api;
pub mod initialization;

pub struct BackendState {
    pub shared: shared::AppState,
    pub db: sqlite::SqlitePool,
}
