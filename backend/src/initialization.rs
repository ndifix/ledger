use sqlx::{self, sqlite};
use std::sync;

pub async fn init_appstate(db_url: &str) -> sync::Arc<crate::BackendState> {
    let db = initialize_db(db_url).await;

    let accounts = load_accounts_from_db(&db).await;
    let shared_state = shared::AppState {
        account_names: sync::RwLock::new(shared::AccountNames { names: accounts }),
    };
    let backend_state = crate::BackendState {
        shared: shared_state,
        db,
    };

    sync::Arc::new(backend_state)
}

pub async fn initialize_db(db_url: &str) -> sqlite::SqlitePool {
    let db = sqlite::SqlitePool::connect(db_url)
        .await
        .expect("Failed to connect to database");
    create_account_table(&db).await;
    db
}

async fn create_account_table(pool: &sqlite::SqlitePool) {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS accounts (
            name TEXT PRIMARY KEY
        )",
    )
    .execute(pool)
    .await
    .expect("Failed to create accounts table");
}

async fn load_accounts_from_db(db: &sqlite::SqlitePool) -> Vec<String> {
    let mut accounts = Vec::new();
    if let Ok(rows) = sqlx::query!("SELECT name FROM accounts")
        .fetch_all(db)
        .await
    {
        for row in rows {
            if let Some(name) = row.name {
                accounts.push(name);
            }
        }
    }
    accounts.sort();
    accounts
}
