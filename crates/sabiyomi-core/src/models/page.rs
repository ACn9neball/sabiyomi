use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Page {
    pub url: String,
    pub file_name: String,
    pub headers: HashMap<String, String>,
    pub index: usize,
}
