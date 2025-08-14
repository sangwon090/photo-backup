use std::collections::BTreeMap;

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    pub from_dir: String,
    pub to_dir: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Lock {
    pub files: BTreeMap<String, bool>,    
}