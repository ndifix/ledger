use std::{collections, sync};

use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub struct AppState {
    pub account_names: sync::RwLock<AccountNames>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountNames {
    pub names: collections::HashSet<String>,
}
