use shared::AccountNames;
use sqlx::{self, Row, sqlite};
use std::sync;

pub async fn init_appstate(db_url: &str) -> sync::Arc<crate::BackendState> {
    let db = initialize_db(db_url).await;

    let accounts = load_accounts_from_db(&db).await;
    let shared_state = shared::AppState {
        account_names: sync::RwLock::new(accounts),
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

    sqlx::migrate!("../migrations")
        .run(&db)
        .await
        .expect("Failed to run database migrations");
    db
}

async fn load_accounts_from_db(db: &sqlite::SqlitePool) -> AccountNames {
    let mut accounts = Vec::new();
    if let Ok(rows) = sqlx::query("SELECT id, name FROM accounts")
        .fetch_all(db)
        .await
    {
        let entries = rows
            .into_iter()
            .map(|row| {
                if let Some(id) = row.try_get("id").ok()
                    && let Some(name) = row.try_get("name").ok()
                {
                    Some(shared::AccountEntry { id, name })
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        accounts = entries.into_iter().flatten().collect();
    }
    AccountNames { entries: accounts }
}
