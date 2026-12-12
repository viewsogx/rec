use anyhow::Error;
use globset::{self, Glob, GlobSet, GlobSetBuilder};
use rusqlite_from_row::FromRow;
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::OnceLock};

use crate::utils::normalize_path;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Project {
    pub ignore: Vec<String>,
    pub name: String,
    pub remote: String,
    pub branch: String,
    pub id: Option<String>,

    #[serde(skip)]
    pub matcher: OnceLock<GlobSet>,
}

impl Project {
    pub fn create_or_get_matcher(&self) -> Result<&GlobSet, Error> {
        if let Some(matcher) = self.matcher.get() {
            return Ok(matcher);
        }

        let mut builder = GlobSetBuilder::new();

        for ignore in &self.ignore {
            builder.add(Glob::new(ignore)?);
            builder.add(Glob::new(&format!("**/{}", ignore))?);
        }

        let matcher = builder.build()?;

        self.matcher.set(matcher).unwrap();

        Ok(self.matcher.get().unwrap())
    }
    pub fn ignores(&self, path: &Path) -> Result<bool, Error> {
        let path = normalize_path(path);
        if Path::new(&path)
            .file_name()
            .is_some_and(|name| name == "rec.toml")
        {
            return Ok(true);
        };
        Ok(self.create_or_get_matcher()?.is_match(&path))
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
