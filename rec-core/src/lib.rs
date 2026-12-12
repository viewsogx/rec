pub mod models;
pub mod utils;

use anyhow::{Error, anyhow};
use models::{Config, File, Project, Save, ShortFile};
use rusqlite::{Connection, params};
use rusqlite_from_row::FromRow;
use std::{
    env,
    fs::{self},
    path::Path,
};
use std::{path::PathBuf, sync::LazyLock};
use utils::{generate_id, get_timestamp};
use zstd::{
    bulk::{compress, decompress},
    zstd_safe::WriteBuf,
};

use crate::{models::ChangedFile, utils::normalize_path};
pub static DATA_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    dirs::data_dir()
        .expect("Could not determine data directory")
        .join(".rec")
});

/// Saves the current working directory and returns the files that were too
/// large to be stored.
pub fn save(db: &Connection, comment: &str, project: &Project) -> Result<Vec<ShortFile>, Error> {
    let save_id = generate_id(8);
    let large_files = save_files(db, Path::new("."), project, &save_id)?;
    let insert_query = format!(
        r#"INSERT INTO "saves_{}"
( id, timestamp, branch, comment)
VALUES ( ?, ?, ?, ?);"#,
        project.id.as_ref().unwrap()
    );
    db.execute(
        &insert_query,
        params![
            save_id,
            get_timestamp().to_string(),
            &project.branch,
            comment
        ],
    )?;

    Ok(large_files)
}

fn all_files_in(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            files.extend(all_files_in(&path)?);
        } else {
            files.push(path);
        }
    }
    Ok(files)
}

fn save_files(
    db: &Connection,
    dir: &Path,
    project: &Project,
    save_id: &str,
) -> Result<Vec<ShortFile>, Error> {
    let mut large_files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_name = path.file_name().unwrap().to_string_lossy().to_string();
        let absolute_path = path.canonicalize()?.to_string_lossy().to_string();

        if project.ignores(&path) {
            continue;
        }
        if path.is_dir() {
            large_files.extend(save_files(db, &path, project, save_id)?);
        } else {
            let file_size = fs::metadata(&path)?.len();
            if file_size > 2_100_000_000 {
                large_files.push(ShortFile {
                    file_name,
                    size: file_size,
                });
                continue;
            }
            let compression_level = if file_size > 500_000_000 {
                12
            } else if file_size > 4_000_000 {
                7
            } else {
                3
            };
            let file_content = fs::read(&path)?;
            let file_hash = blake3::hash(&file_content).to_hex().to_string();

            let data_dir = DATA_DIR.join("data");
            fs::create_dir_all(&data_dir)?;
            let data_dir = data_dir.join(&file_hash);

            if !fs::exists(&data_dir)? {
                let compressed_data: Vec<u8> =
                    compress(file_content.as_slice(), compression_level)?;
                fs::write(data_dir, compressed_data)?
            }
            let normalized_path = normalize_path(Path::new(&absolute_path));
            // INSERT NEW HASH
            let insert_query = format!(
                r#"INSERT INTO "hashes_{}"
        (id, save_id, file_name, hash, size)
        VALUES ( ?, ?, ?, ?, ?);"#,
                project.id.as_ref().unwrap()
            );
            db.execute(
                &insert_query,
                params![
                    generate_id(8),
                    save_id,
                    normalized_path,
                    file_hash,
                    file_size.to_string()
                ],
            )?;
        }
    }

    Ok(large_files)
}

pub fn init() -> Result<(), Error> {
    let default_name = env::current_dir()?
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("untitled-project")
        .to_string();
    let project: Project = Project {
        name: default_name,
        branch: "main".into(),
        ignore: Vec::new(),
        remote: "https://recbase.live/[username]".into(),
        id: Some(generate_id(8)),
    };
    let config = Config { config: project };
    fs::write("rec.toml", toml::to_string_pretty(&config)?)?;
    Ok(())
}

/// Returns all unsaved filenames and their line counts
pub fn status(db: &Connection, project: &Project) -> Result<Vec<ChangedFile>, Error> {
    Ok(vec![ChangedFile {
        file_name: "asd.txt".into(),
        added_lines: 20,
        removed_lines: 40,
    }])
}

pub fn diff(
    db: &Connection,
    project: &Project,
    file_name: &String,
) -> Result<Vec<ChangedFile>, Error> {
    let current_file = fs::read_to_string(file_name)?;
    let project_id = project.id.as_ref().unwrap();
    let query = format!(
        r#"SELECT * FROM "hashes_{}" h INNER JOIN "saves_{}" s on s.id = h.save_id WHERE h.file_name = ?1 LIMIT 1;"#,
        project_id, project_id
    );
    let file_name = normalize_path(Path::new(&env::current_dir()?.join(file_name).as_path()));
    match db.query_one(&query, params![file_name], File::try_from_row) {
        Ok(saved_file) => {
            let file_location =
                normalize_path(DATA_DIR.join("data").join(saved_file.hash).as_path());

            match fs::read(file_location) {
                Ok(data) => {
                    let size: usize = saved_file.size.parse()?;

                    let decompressed = decompress(&data, size)?;
                    let saved_file = String::from_utf8(decompressed)?;
                    let saved_lines: Vec<&str> = saved_file.split("\n").collect();
                    let current_lines: Vec<&str> = current_file.split("\n").collect();

                    let length = if saved_lines.len() < current_lines.len() {
                        saved_lines.len()
                    } else {
                        current_lines.len()
                    };

                    for i in 200..length {
                        if saved_lines[i] != current_lines[i] {
                            println!("line changed: {}", saved_lines[i])
                        }
                    }
                }
                Err(err) => {
                    eprintln!("{err}");
                    return Err(Error::msg(format!(
                        "Error occurred when reading saved file: {file_name}"
                    )));
                }
            }
        }

        Err(err) => {
            eprintln!("{err}");
            return Err(Error::msg(format!(
                "Unexpected error occurred while fetch last save: {file_name}"
            )));
        }
    }

    Ok(vec![])
}

pub fn load(db: &Connection, save_id: &String, project: &Project) -> Result<(), Error> {
    let query = format!(
        r#"SELECT * FROM "hashes_{}" WHERE save_id = "{save_id}";"#,
        project.id.as_ref().unwrap(),
    );
    let Ok(files): Result<Vec<File>, _> = db
        .prepare(&query)?
        .query_map([], File::try_from_row)?
        .collect()
    else {
        return Err(Error::msg(format!(
            "Unexpected error occurred while loading save: {save_id}"
        )));
    };

    if files.len() == 0 {
        return Err(Error::msg("No matching save found"));
    }

    let mut saved_paths: Vec<&String> = Vec::new();
    for file in &files {
        saved_paths.push(&file.file_name);
        let file_path = Path::new(&file.file_name);
        let file_name = &file_path.file_name().unwrap().to_string_lossy().to_string();
        if file_name == "rec.toml" || project.ignores(file_path) {
            continue;
        }

        let size: usize = file.size.parse()?;

        let data_dir = DATA_DIR.join("data").join(&file.hash);
        let Ok(data) = fs::read(data_dir) else {
            return Err(anyhow!("No save found for file: {}", file.file_name));
        };
        let decompressed = decompress(&data, size)?;
        if !fs::exists(&file.file_name)? {
            let parent = file_path.parent().unwrap();
            let parent_string = parent.to_string_lossy().to_string();
            fs::create_dir_all(parent_string)?;
        }
        fs::write(&file.file_name, decompressed)
            .map_err(|e| anyhow!("Failed to restore '{}': {}", file.file_name, e))?;
    }

    delete_not_saved(Path::new("."), project, &saved_paths)?;
    Ok(())
}

fn delete_not_saved(path: &Path, project: &Project, saved_paths: &[&String]) -> Result<(), Error> {
    for entry in fs::read_dir(path)? {
        let entry = entry?.path();
        if project.ignores(&entry) {
            continue;
        }

        if entry.is_dir() {
            delete_not_saved(&entry, project, saved_paths)?;
            if fs::read_dir(&entry)?.next().is_none() {
                fs::remove_dir(&entry)?;
            }
            continue;
        }

        let existing_path = entry.canonicalize()?.to_string_lossy().to_string();
        if !saved_paths.iter().any(|saved| **saved == existing_path) {
            fs::remove_file(&entry)?;
        }
    }

    Ok(())
}

pub fn list(db: &Connection, project: &Project, limit: u32) -> Result<Vec<Save>, Error> {
    let query = format!(
        r#"SELECT * FROM "saves_{}" ORDER BY timestamp DESC LIMIT {limit};"#,
        project.id.as_ref().unwrap(),
    );
    let Ok(saves): Result<Vec<Save>, _> = db
        .prepare(&query)?
        .query_map([], Save::try_from_row)?
        .collect()
    else {
        return Err(Error::msg(format!(
            "Unexpected error occurred while fetching saves for project: {}",
            project.name
        )));
    };
    Ok(saves)
}
