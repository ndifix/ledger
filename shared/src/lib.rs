use std::sync;

use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub struct AppState {
    pub account_names: sync::RwLock<AccountNames>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountNames {
    pub entries: Vec<AccountEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountEntry {
    pub id: i64,
    pub name: String,
}
