use colored::Colorize;
use rec_core::models::{Config, Project};
use rec_core::utils::{generate_id, validate_id};
use rec_core::{DATA_DIR, create_branch, get_active_branch, init, switch_branch};
use rusqlite::Connection;
use std::{fs, io};

fn create_project_tables(db: &mut Connection, project: &Project) -> bool {
    let Ok(tx) = db.transaction() else {
        eprintln!("Error: Couldn't prepare local database transaction");
        return false;
    };

    let project_id = project.id.as_ref().unwrap();
    let create_hash_table = format!(
        r#"CREATE TABLE IF NOT EXISTS "hashes_{project_id}" (id INTEGER PRIMARY KEY AUTOINCREMENT, save_id TEXT NOT NULL, file_name TEXT NOT NULL, hash TEXT NOT NULL, size TEXT NOT NULL);

        CREATE INDEX IF NOT EXISTS "idx_hashes_{project_id}"
        ON "hashes_{project_id}"(hash);
        "#
    );
    let create_save_table = format!(
        r#"CREATE TABLE IF NOT EXISTS "saves_{project_id}" (id TEXT PRIMARY KEY, timestamp INTEGER NOT NULL, branch TEXT NOT NULL, comment TEXT NOT NULL, generated BOOLEAN NOT NULL DEFAULT FALSE, author TEXT NOT NULL)"#
    );

    let create_auth_table = r#"CREATE TABLE IF NOT EXISTS access_tokens (id INTEGER PRIMARY KEY AUTOINCREMENT, user_id TEXT NOT NULL, remote TEXT NOT NULL, token_hash TEXT NOT NULL, credential TEXT NOT NULL, active BOOLEAN NOT NULL DEFAULT FALSE, UNIQUE(remote, credential));

        CREATE UNIQUE INDEX IF NOT EXISTS one_active_remote
        ON access_tokens(remote)
        WHERE active = 1;
        "#;

    let create_branches_table = format!(
        r#"CREATE TABLE IF NOT EXISTS "branches_{project_id}" (id INTEGER PRIMARY KEY AUTOINCREMENT, author TEXT NOT NULL, name TEXT NOT NULL, active BOOLEAN NOT NULL DEFAULT FALSE, head_save_id TEXT, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, UNIQUE(name));

        CREATE UNIQUE INDEX IF NOT EXISTS one_active_branch
        ON "branches_{project_id}"(name)
        WHERE active = 1;
        "#
    );

    if let Err(err) = tx
        .execute_batch(&create_hash_table)
        .and_then(|_| tx.execute(&create_save_table, []))
        .and_then(|_| tx.execute_batch(&create_auth_table))
        .and_then(|_| tx.execute_batch(&create_branches_table))
    {
        eprintln!("Couldn't prepare local database:\n{}", err.to_string());
        return false;
    }

    if let Err(err) = tx.commit() {
        eprintln!("{err}");
        return false;
    }
    true
}

fn load_project() -> Option<Project> {
    let Ok(toml) = fs::read_to_string("rec.toml") else {
        eprintln!("{} file couldn't be found.", "rec.toml".red());
        println!(
            "Initialize {} in current directory? (y/N)",
            "rec project".yellow()
        );
        let mut answer = String::new();
        io::stdin().read_line(&mut answer).unwrap();

        if answer.trim().to_lowercase() == "y" {
            match init() {
                Ok(()) => println!(
                    "{}",
                    "Successfully initialized rec project (rec.toml created)".bright_green()
                ),
                Err(err) => eprintln!("Failed to initialize project:\n{}", err.to_string()),
            }
        }
        return None;
    };

    let Ok(config): Result<Config, _> = toml::from_str(&toml) else {
        eprintln!("Parsing error: Invalid rec.toml file");
        return None;
    };
    let mut project = config.config;

    // CHECK OR GENERATE PROJECT ID
    if let Some(id) = &project.id {
        if !validate_id(id) {
            eprintln!("Parsing error: Invalid id specified in rec.toml");
            return None;
        }
    } else {
        let proj_id = generate_id();
        if let Err(err) = fs::write("rec.toml", format!("{toml}\nid = \"{proj_id}\"")) {
            eprintln!("Failed to update rec.toml:\n{}", err.to_string());
            return None;
        }
        project.id = Some(proj_id);
    }

    Some(project)
}

fn open_db() -> Option<Connection> {
    let data_dir = DATA_DIR.as_path();

    if let Err(err) = fs::create_dir_all(data_dir.join("db")) {
        eprintln!("Couldn't create data directory:\n{}", err.to_string());
        return None;
    }

    #[cfg(windows)]
    hf::hide(data_dir).unwrap();

    match Connection::open(data_dir.join("db").join("data.sqlite")) {
        Ok(db) => Some(db),
        Err(_) => {
            eprintln!("Couldn't connect to local database.");
            None
        }
    }
}

pub fn open_project(user: Option<&str>) -> Option<(Connection, Project)> {
    let mut project = load_project()?;
    let mut db = open_db()?;

    if !create_project_tables(&mut db, &project) {
        return None;
    }
    if let Some(user) = user {
        match get_active_branch(&db, &project) {
            Err(err) => {
                eprintln!("{err}");
                println!("Attempting to create local BRANCH {}", "main".yellow());

                let Ok(tx) = db.transaction() else {
                    eprintln!("Error: Couldn't prepare local database transaction");
                    return None;
                };

                if let Err(err) =
                    create_branch(&tx, &project, &user.to_string(), None, &"main".to_string())
                {
                    eprintln!("Failed to create default BRANCH main: {err}");
                    return None;
                };
                if let Err(err) = switch_branch(&tx, &project, &"main".to_string()) {
                    eprintln!("Failed to switch to default BRANCH main: {err}");
                    return None;
                };
                if let Err(err) = tx.commit() {
                    eprintln!("Failed to commit local database transaction: {err}");
                    return None;
                };

                println!("Created default BRANCH {}", "main".yellow())
            }
            Ok(active_branch) => {
                project.branch = active_branch;
            }
        }
    }

    Some((db, project))
}
