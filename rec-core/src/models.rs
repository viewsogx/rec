use anyhow::Error;
use globset::{self, Glob, GlobSet, GlobSetBuilder};
use rusqlite_from_row::FromRow;
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::OnceLock};

use crate::{
    models::Credential::{Email, Username},
    utils::{get_timestamp, normalize_path},
};

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Project {
    pub id: Option<String>,
    pub name: String,
    pub remotes: Vec<String>,
    pub ignore: Vec<String>,

    #[serde(skip)]
    pub branch: Branch,
    #[serde(skip)]
    pub matcher: OnceLock<GlobSet>,
}

#[derive(FromRow, Debug)]
pub struct Branch {
    pub id: u32,
    pub author: String,
    pub name: String,
    pub head_save_id: Option<String>,
    pub active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Default for Branch {
    fn default() -> Self {
        Self {
            name: "main".into(),
            id: u32::default(),
            author: String::default(),
            head_save_id: None,
            active: false,
            created_at: get_timestamp(),
            updated_at: get_timestamp(),
        }
    }
}

pub struct CleanReport {
    pub deleted_hash_entries: usize,
    pub deleted_hash_files: usize,
    pub freed_bytes: u64,
}

pub enum Credential {
    Email(String),
    Username(String),
}

impl Credential {
    pub fn to_string(&self) -> String {
        match self {
            Email(c) | Username(c) => c.to_string(),
        }
    }
}

#[derive(FromRow)]
pub struct LocalAccessToken {
    pub user_id: String,
    pub remote: String,
    pub token_hash: String,
    pub credential: String,
}

impl Project {
    pub fn create_or_get_matcher(&self) -> Result<&GlobSet, Error> {
        if let Some(matcher) = self.matcher.get() {
            return Ok(matcher);
        }

        let mut builder = GlobSetBuilder::new();

        for ignore in &self.ignore {
            builder.add(Glob::new(ignore)?);
            builder.add(Glob::new(&format!("**/{ignore}"))?);
            builder.add(Glob::new(&format!("{ignore}/**"))?);
        }
        builder.add(Glob::new("rec.toml")?);
        builder.add(Glob::new("./rec.toml")?);
        let matcher = builder.build()?;

        self.matcher.set(matcher).unwrap();

        Ok(self.matcher.get().unwrap())
    }
    pub fn ignores(&self, path: &Path) -> Result<bool, Error> {
        let path = normalize_path(path)?;
        Ok(self.create_or_get_matcher()?.is_match(&path))
    }
}

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub config: Project,
}

#[derive(FromRow, Debug)]
pub struct FileHash {
    pub id: u32,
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

#[derive(Debug)]
pub struct ChangedFile {
    pub file_name: String,
    pub changed_lines: Vec<ChangedLine>,
    pub created: bool,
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
    pub timestamp: i64,
    pub branch: String,
    pub comment: String,
    pub generated: bool,
    pub author: String,
}
