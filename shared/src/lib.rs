use std::collections;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountNames {
    pub names: collections::HashSet<String>,
}
