use std::{collections::HashMap, path::PathBuf};

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct VariantHash {
    id: String,
    hashes: HashMap<PathBuf, String>,
}
