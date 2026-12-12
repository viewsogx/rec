use std::{
    path::{Path, PathBuf},
    str::FromStr,
};

use rusqlite_from_row::FromRow;
use serde::{Deserialize, Serialize};

use crate::utils::normalize_path;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Project {
    pub ignore: Vec<String>,
    pub name: String,
    pub remote: String,
    pub branch: String,
    pub id: Option<String>,
}

impl Project {
    pub fn ignores(&self, path: &Path) -> bool {
        let path = normalize_path(path);
        if PathBuf::from_str(&path).unwrap().file_name().unwrap() == "rec.toml" {
            return true;
        }
        for ignored in &self.ignore {
            let mut full: &str = &["/", ignored].concat();
            if let Some(stripped) = ignored.strip_prefix("*") {
                full = stripped;
            } else if let Some(stripped) = ignored.strip_suffix("*") {
                full = stripped;
            }

            if path.contains(full) {
                return true;
            }
        }
        false
    }
}

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub config: Project,
}

#[derive(FromRow, Debug)]
pub struct File {
    pub id: String,
    pub save_id: String,
    pub file_name: String,
    pub hash: String,
    pub size: String,
}

#[derive(Debug)]
pub struct ShortFile {
    pub file_name: String,
    pub size: u64,
}

#[derive(FromRow, Debug)]
pub struct ChangedFile {
    pub file_name: String,
    pub added_lines: u32,
    pub removed_lines: u32,
}

#[derive(Debug)]
pub struct ChangedLine {
    pub line_number: usize,
    pub added: bool,
    pub content: String,
}

#[derive(FromRow, Debug)]
pub struct Save {
    pub id: String,
    pub timestamp: String,
    pub branch: String,
    pub comment: String,
}
