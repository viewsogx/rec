pub mod models;
pub mod utils;

use anyhow::{Error, anyhow};
use models::{ChangedLine, Config, FileHash, Project, Save, ShortFile};
use rusqlite::{Connection, Error as RusqliteError, Transaction, params};
use rusqlite_from_row::FromRow;
use std::collections::HashSet;
use std::str::FromStr;
use std::sync::OnceLock;
use std::{env, fs, path::Path};
use std::{path::PathBuf, sync::LazyLock};
use utils::{generate_id, get_timestamp};
use zstd::bulk::{compress, decompress};

use crate::models::{Branch, CleanReport, Credential};
use crate::{models::ChangedFile, utils::normalize_path};

pub static DATA_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    dirs::data_dir()
        .expect("Could not determine data directory")
        .join(".rec")
});

pub fn set_local_user(credential: &Credential) -> Result<(), Error> {
    fs::write(DATA_DIR.join("ALIAS"), credential.to_string())?;
    Ok(())
}

pub fn get_local_user() -> Result<String, Error> {
    Ok(fs::read_to_string(DATA_DIR.join("ALIAS"))?)
}

pub fn create_branch(
    tx: &Transaction,
    project: &Project,
    user: &String,
    head_save_id: Option<&String>,
    branch_name: &String,
) -> Result<(), Error> {
    // TODO. change the head_save_id, updated_at if the branch exists
    let create_branch_query = format!(
        r#"INSERT INTO "branches_{}"(author, name, active, head_save_id, created_at, updated_at) VALUES(?, ?, ?, ?, ?, ?)
        ON CONFLICT(name) DO UPDATE SET
            name = excluded.name,
            created_at = excluded.created_at;"#,
        project.id.as_ref().unwrap()
    );
    let timestamp = get_timestamp();

    tx.execute(
        &create_branch_query,
        params![user, branch_name, false, head_save_id, timestamp, timestamp],
    )?;
    Ok(())
}
pub fn switch_branch(
    tx: &Transaction,
    project: &Project,
    branch_name: &String,
) -> Result<(), Error> {
    let project_id = &project.id.as_ref().unwrap();
    tx.execute(
        &format!(r#"UPDATE "branches_{}" SET active = 0"#, project_id),
        [],
    )?;
    tx.execute(
        &format!(
            r#"UPDATE "branches_{}" SET active = 1 WHERE name = ?"#,
            project_id
        ),
        params![branch_name],
    )?;

    update_toml(Project {
        ignore: project.ignore.clone(),
        name: project.name.clone(),
        remotes: project.remotes.clone(),
        branch: Branch::default(),
        id: project.id.clone(),
        matcher: OnceLock::new(),
    })?;
    Ok(())
}

pub fn get_active_branch(db: &Connection, project: &Project) -> Result<Branch, Error> {
    let query = format!(
        r#"SELECT * FROM "branches_{}" WHERE active = 1"#,
        project.id.as_ref().unwrap()
    );
    Ok(db
        .query_one(&query, [], Branch::try_from_row)
        .map_err(|_| anyhow!("No active branch found"))?)
}
pub fn get_all_branches(db: &Connection, project: &Project) -> Result<Vec<Branch>, RusqliteError> {
    let query = format!(
        r#"SELECT * FROM "branches_{}""#,
        project.id.as_ref().unwrap()
    );
    db.prepare(&query)?
        .query_map([], Branch::try_from_row)?
        .collect::<Result<Vec<Branch>, _>>()
}

pub fn get_branch(
    db: &Connection,
    project: &Project,
    branch_name: &String,
) -> Result<Branch, Error> {
    let query = format!(
        r#"SELECT * FROM "branches_{}" WHERE name = ?"#,
        project.id.as_ref().unwrap()
    );
    Ok(db
        .query_one(&query, params![branch_name], Branch::try_from_row)
        .map_err(|_| anyhow!("Branch not found"))?)
}

/// Saves the specified directory and returns the files that were too large to be stored.
pub fn save(
    db: &mut Connection,
    direcory: &Path,
    comment: &str,
    project: &Project,
    user: &String,
    generated: bool,
) -> Result<Vec<ShortFile>, Error> {
    let save_id = generate_id();
    clean(db, project)?;
    if !generated
        && get_last_save(db, project).is_ok()
        && status(db, project).is_ok_and(|s| s.is_empty())
    {
        return Err(anyhow!("No files were changed"));
    }

    let tx = db.transaction()?;

    let large_files = save_files(&tx, direcory, project, &save_id)?;

    create_branch(&tx, project, user, Some(&save_id), &project.branch.name)?;
    switch_branch(&tx, project, &project.branch.name)?;

    let save_query = format!(
        r#"INSERT INTO "saves_{}"
( id, timestamp, branch, comment, generated, author)
VALUES ( ?, ?, ?, ?, ?, ?)"#,
        project.id.as_ref().unwrap()
    );
    tx.execute(
        &save_query,
        params![
            save_id,
            get_timestamp(),
            &project.branch.name,
            comment,
            generated,
            user
        ],
    )?;
    tx.commit()?;
    Ok(large_files)
}

fn get_directory(dir: &Path, project: &Project) -> Result<HashSet<PathBuf>, Error> {
    let mut files = HashSet::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if project.ignores(path.as_path())? {
            continue;
        }
        let path = PathBuf::from_str(&normalize_path(&path)?)?;

        if path.is_dir() {
            files.extend(get_directory(&path, project)?);
        }
        files.insert(path);
    }
    Ok(files)
}

fn save_files(
    db: &Transaction,
    directory: &Path,
    project: &Project,
    save_id: &str,
) -> Result<Vec<ShortFile>, Error> {
    let mut large_files = Vec::new();
    for path in get_directory(directory, project)? {
        if path.is_dir() || path.is_symlink() {
            continue;
        }
        let absolute_path = path.to_str().unwrap().to_string();
        let file_size = fs::metadata(&path)?.len();
        if file_size > 2_100_000_000 {
            large_files.push(ShortFile {
                file_name: absolute_path,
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

        let data_dir = DATA_DIR.join("objects").join(project.id.as_ref().unwrap());
        fs::create_dir_all(&data_dir)?;
        let data_dir = data_dir.join(&file_hash);

        if !fs::exists(&data_dir)? {
            let compressed_data: Vec<u8> = compress(file_content.as_slice(), compression_level)?;
            fs::write(data_dir, compressed_data)?
        }

        // INSERT NEW HASH
        let insert_query = format!(
            r#"INSERT INTO "hashes_{}"
        (save_id, file_name, hash, size)
        VALUES (?, ?, ?, ?)"#,
            project.id.as_ref().unwrap()
        );
        db.execute(
            &insert_query,
            params![save_id, absolute_path, file_hash, file_size.to_string()],
        )?;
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
        branch: Branch::default(),
        ignore: Vec::new(),
        remotes: vec!["recbase.live".into()],
        id: Some(generate_id()),
        matcher: OnceLock::new(),
    };
    update_toml(project)?;
    Ok(())
}

pub fn update_toml(project: Project) -> Result<(), Error> {
    let project_config = Config { config: project };
    fs::write("rec.toml", toml::to_string_pretty(&project_config)?)?;
    Ok(())
}

/// Returns all unsaved filenames and their line counts
pub fn status(db: &Connection, project: &Project) -> Result<Vec<ChangedFile>, Error> {
    let mut changed_files: Vec<ChangedFile> = Vec::new();
    let project_id = project.id.as_ref().unwrap();

    let query = format!(
        r#"SELECT file_name FROM "hashes_{}" WHERE save_id = "{}" AND branch = ?"#,
        project_id,
        get_last_save(db, project)?.id
    );

    let saved_files: HashSet<String> = db
        .prepare(&query)?
        .query_map(params![project.branch.name], |row| row.get(0))?
        .collect::<Result<HashSet<String>, rusqlite::Error>>()?;

    if saved_files.is_empty() {
        return Err(anyhow!("No save found to compare to."));
    }
    let current_dir = get_directory(Path::new("."), project)?;

    for path in &current_dir {
        if !path.is_dir() && !saved_files.contains(path.to_str().unwrap()) {
            changed_files.push(ChangedFile {
                file_name: path.to_string_lossy().to_string(),
                changed_lines: vec![],
                created: true,
            });
        }
    }
    for file_name in saved_files {
        if !current_dir.contains(&PathBuf::from_str(&file_name)?) {
            changed_files.push(ChangedFile {
                file_name: file_name,
                changed_lines: vec![],
                created: false,
            });
            continue;
        }

        match diff(db, project, Path::new(&file_name)) {
            Ok(diff) => {
                if !diff.is_empty() {
                    changed_files.push(ChangedFile {
                        file_name: file_name,
                        changed_lines: diff,
                        created: false,
                    });
                }
            }
            Err(cause) => return Err(cause),
        }
    }
    Ok(changed_files)
}

pub fn diff(
    db: &Connection,
    project: &Project,
    file_path: &Path,
) -> Result<Vec<ChangedLine>, Error> {
    let file_path = normalize_path(file_path)?;
    let current_file = fs::read(&file_path)?;
    let project_id = project.id.as_ref().unwrap();
    let query = format!(
        r#"SELECT * FROM "hashes_{}" WHERE file_name = ?1 AND save_id = "{}" AND branch = ?"#,
        project_id,
        get_last_save(db, project)?.id
    );
    match db.query_one(
        &query,
        params![file_path, project.branch.name],
        FileHash::try_from_row,
    ) {
        Ok(saved_file_struct) => {
            // if hashes match, return early
            if saved_file_struct.hash == blake3::hash(&current_file).to_hex().to_string() {
                return Ok(vec![]);
            }
            let file_location = normalize_path(
                DATA_DIR
                    .join("objects")
                    .join(project_id)
                    .join(saved_file_struct.hash)
                    .as_path(),
            )?;

            match fs::read(file_location) {
                Ok(data) => {
                    let decompressed = decompress(&data, saved_file_struct.size.parse::<usize>()?)?;

                    return Ok(diff_contents(&decompressed, &current_file));
                }
                Err(err) => {
                    return Err(anyhow!(
                        "Error occurred when reading saved file: {file_path}\n{err}"
                    ));
                }
            }
        }

        Err(e) => {
            return Err(anyhow!(e));
        }
    }
}

/// Compares file contents, using a single marker when either version is binary.
fn diff_contents(saved: &[u8], current: &[u8]) -> Vec<ChangedLine> {
    let saved_text = std::str::from_utf8(saved)
        .ok()
        .filter(|text| !text.contains('\0'));
    let current_text = std::str::from_utf8(current)
        .ok()
        .filter(|text| !text.contains('\0'));

    match (saved_text, current_text) {
        (Some(saved_text), Some(current_text)) => {
            let saved_lines: Vec<&str> = saved_text.split_inclusive('\n').collect();
            let current_lines: Vec<&str> = current_text.split_inclusive('\n').collect();
            changed_lines(&saved_lines, &current_lines)
        }
        _ if saved == current => Vec::new(),
        _ => vec![ChangedLine {
            line_number: 1,
            added: true,
            content: "Binary file changed".to_string(),
        }],
    }
}

fn display_line(line: &str) -> &str {
    line.strip_suffix("\r\n")
        .or_else(|| line.strip_suffix('\n'))
        .unwrap_or(line)
}

/// Returns the added and removed lines between the saved and current version.
fn changed_lines(saved_lines: &[&str], current_lines: &[&str]) -> Vec<ChangedLine> {
    let mut lcs = vec![vec![0; current_lines.len() + 1]; saved_lines.len() + 1];
    for i in (0..saved_lines.len()).rev() {
        for j in (0..current_lines.len()).rev() {
            lcs[i][j] = if saved_lines[i] == current_lines[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }

    let mut changes = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < saved_lines.len() || j < current_lines.len() {
        if i < saved_lines.len() && j < current_lines.len() && saved_lines[i] == current_lines[j] {
            i += 1;
            j += 1;
        } else if i < saved_lines.len()
            && (j == current_lines.len() || lcs[i + 1][j] >= lcs[i][j + 1])
        {
            changes.push(ChangedLine {
                line_number: i + 1,
                added: false,
                content: display_line(saved_lines[i]).to_string(),
            });
            i += 1;
        } else {
            changes.push(ChangedLine {
                line_number: j + 1,
                added: true,
                content: display_line(current_lines[j]).to_string(),
            });
            j += 1;
        }
    }

    changes
}

pub fn get_last_save(db: &Connection, project: &Project) -> Result<Save, Error> {
    let query = format!(
        r#"SELECT * FROM "saves_{}" WHERE branch = ? ORDER BY timestamp DESC LIMIT 1"#,
        project.id.as_ref().unwrap()
    );
    let Ok(last_save) = db.query_one(&query, params![project.branch.name], Save::try_from_row)
    else {
        return Err(anyhow!("No saves were made yet"));
    };
    Ok(last_save)
}

pub fn revert(mut db: &mut Connection, project: &Project, user: &String) -> Result<String, Error> {
    let last_save = get_last_save(db, project)?;
    load(&mut db, &last_save.id, project, user, false, false)?;
    Ok(last_save.id)
}

pub fn load(
    mut db: &mut Connection,
    save_id: &String,
    project: &Project,
    user: &String,
    generate_save: bool,
    user_called: bool,
) -> Result<(), Error> {
    if user_called && !status(db, project)?.is_empty() {
        return Err(anyhow!(
            "There are unsaved changes. Please revert before loading: rec revert"
        ));
    };
    let query = format!(
        r#"SELECT * FROM "hashes_{}" WHERE save_id = "{save_id}""#,
        project.id.as_ref().unwrap(),
    );
    let Ok(files): Result<Vec<FileHash>, _> = db
        .prepare(&query)?
        .query_map([], FileHash::try_from_row)?
        .collect()
    else {
        return Err(anyhow!(
            "Unexpected error occurred while loading save: {save_id}"
        ));
    };

    if files.len() == 0 {
        return Err(anyhow!("No matching save found"));
    }

    let mut saved_paths: Vec<String> = Vec::new();
    for file in &files {
        saved_paths.push(file.file_name.to_string());
        let file_path = PathBuf::from(&file.file_name);

        if fs::exists(&file_path)? && fs::metadata(&file_path)?.permissions().readonly() {
            return Err(anyhow!(
                "Fatal error: Read-only file can't be restored: {:?} ",
                file_path
            ));
        }

        if project.ignores(&file_path).is_ok_and(|ignores| ignores) {
            continue;
        }

        let data_dir = DATA_DIR
            .join("objects")
            .join(project.id.as_ref().unwrap())
            .join(&file.hash);
        let Ok(data) = fs::read(data_dir) else {
            return Err(anyhow!(
                "Fatal error: No save found for file (corrupted or missing from data directory): {:?} ",
                file_path
            ));
        };
        let decompressed = decompress(&data, file.size.parse::<usize>()?)?;
        if !fs::exists(&file_path)? {
            let parent = file_path.parent().unwrap();
            fs::create_dir_all(parent)?;
        }
        fs::write(&file_path, decompressed)
            .map_err(|e| anyhow!("Failed to restore '{:?}': {}", file_path, e))?;
    }

    delete_not_saved(Path::new("."), project, &saved_paths)?;
    if generate_save {
        save(
            &mut db,
            Path::new("."),
            &format!("<< Loaded save: {} >>", save_id).to_string(),
            project,
            user,
            true,
        )?;
    }

    Ok(())
}

fn delete_not_saved(
    path: &Path,
    project: &Project,
    saved_paths: &Vec<String>,
) -> Result<(), Error> {
    for entry in get_directory(path, project)? {
        if fs::metadata(&entry)?.len() > 2_100_000_000 {
            continue;
        }
        if entry.is_dir() {
            if fs::read_dir(&entry)?.next().is_none() {
                fs::remove_dir(&entry)?;
            }
            continue;
        }
        if !saved_paths
            .iter()
            .any(|saved| saved == &entry.to_str().unwrap().to_string())
        {
            fs::remove_file(&entry)?;
        }
    }

    Ok(())
}

pub fn list(db: &Connection, project: &Project, limit: u32) -> Result<Vec<Save>, Error> {
    let query = format!(
        r#"SELECT * FROM "saves_{}" WHERE branch = ? ORDER BY timestamp DESC LIMIT {limit}"#,
        project.id.as_ref().unwrap(),
    );
    let Ok(saves): Result<Vec<Save>, _> = db
        .prepare(&query)?
        .query_map(params![project.branch.name], Save::try_from_row)?
        .collect()
    else {
        return Err(anyhow!(
            "Unexpected error occurred while fetching saves for project: {}",
            project.name
        ));
    };
    Ok(saves)
}

pub fn clean(db: &Connection, project: &Project) -> Result<CleanReport, Error> {
    let project_id = project.id.as_ref().unwrap();
    let dir = &DATA_DIR.join("objects").join(project_id);
    fs::create_dir_all(dir)?;
    let hash_file_names: Vec<String> = get_directory(dir, project)?
        .iter()
        .map(|hash| hash.file_name().unwrap().to_string_lossy().to_string())
        .collect();

    // SCENARIO 1: HASH ENTRY WITHOUT CORRESPONDING SAVE (in table) -> delete hash entry
    // SCENARIO 2: HASH ENTRY WITHOUT CORRESPONDING HASH FILE -> delete hash entry
    let query = if hash_file_names.is_empty() {
        format!(
            r#"DELETE FROM "hashes_{}"
               WHERE 1=1 OR save_id NOT IN (SELECT id FROM "saves_{}")"#,
            project_id, project_id
        )
    } else {
        let params = vec!["?"; hash_file_names.len()].join(", ");

        format!(
            r#"DELETE FROM "hashes_{}"
               WHERE hash NOT IN ({})
               OR save_id NOT IN (SELECT id FROM "saves_{}")"#,
            project_id, params, project_id
        )
    };

    let deleted_hash_entries =
        db.execute(&query, rusqlite::params_from_iter(hash_file_names.iter()))?;

    let mut deleted_hash_files = 0;
    let mut freed_bytes = 0;

    // SCENARIO 3: HASH FILE WITHOUT ANY HASH ENTRY REFERENCING IT -> delete saved file
    let query = format!(r#"SELECT hash FROM "hashes_{}""#, project_id);

    let referenced_hashes: HashSet<String> = db
        .prepare(&query)?
        .query_map([], |row| row.get(0))?
        .collect::<Result<HashSet<String>, _>>()?;

    for hash in hash_file_names {
        if !referenced_hashes.contains(&hash) {
            freed_bytes += fs::metadata(dir.join(&hash))?.len();
            deleted_hash_files += 1;
            fs::remove_file(dir.join(hash))?;
        }
    }

    Ok(CleanReport {
        deleted_hash_entries,
        deleted_hash_files,
        freed_bytes,
    })
}
