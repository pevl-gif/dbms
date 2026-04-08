use serde::{Serialize, Deserialize};

pub const DB_META_FILE: &str = "dbmeta.json";

#[derive(Debug, Serialize, Deserialize)]
pub struct DbMetadata {
    pub engine: String,
    pub format_version: u32,
}

impl DbMetadata {
    pub fn new() -> Self {
        Self {
            engine: "own-db".to_string(),
            format_version: 1,
        }
    }
}
