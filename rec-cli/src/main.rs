mod commands;

use anyhow::{Error, anyhow};
use argon2::{Argon2, PasswordHasher};
use colored::Colorize;
use commands::ALL_COMMANDS;
use rec_core::models::{AuthToken, Config, Project};
use rec_core::utils::{generate_id, validate_id};
use rec_core::{DATA_DIR, init};
use rusqlite::Connection;
use std::collections::HashMap;
use std::time::Instant;
use std::{env, fs, io, process::exit};

use crate::commands::{
    branch_command, clean_command, diff_command, init_command, list_command, load_command,
    login_command, merge_command, release_command, revert_command, save_command, status_command,
    sync_command, update_command,
};

fn password_prompt(remote_name: &str) -> Result<String, Error> {
    let prompt = format!("Type password for remote ({remote_name}): ");
    let password = rpassword::prompt_password(prompt)?;
    if !validate_password(&password) {
        return Err(anyhow!("Invalid password!"));
    }
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

fn validate_password(password: &String) -> bool {
    if password.chars().any(|c| c.is_whitespace()) || password.len() < 32 {
        return false;
    }
    true
}

fn create_project_tables(db: &Connection, project: &Project) -> bool {
    let project_id = project.id.as_ref().unwrap();
    let create_hash_table = format!(
        r#"CREATE TABLE IF NOT EXISTS "hashes_{project_id}" (id TEXT PRIMARY KEY, save_id TEXT NOT NULL, file_name TEXT NOT NULL, hash TEXT NOT NULL, size TEXT NOT NULL);
        CREATE INDEX IF NOT EXISTS "idx_hashes_{project_id}"
        ON "hashes_{project_id}"(hash);
        "#
    );
    let create_save_table = format!(
        r#"CREATE TABLE IF NOT EXISTS "saves_{project_id}" (id TEXT PRIMARY KEY, timestamp INTEGER NOT NULL, branch TEXT NOT NULL, comment TEXT NOT NULL, generated BOOLEAN NOT NULL DEFAULT FALSE, author TEXT NOT NULL)"#
    );

    // TODO: create local_auth_tokens table
    let create_auth_table = format!(
        r#"CREATE TABLE IF NOT EXISTS auth (id INTEGER PRIMARY KEY AUTO INCREMENT, remote TEXT, credential TEXT NOT NULL, token TEXT)"#
    );

    if let Err(err) = db
        .execute_batch(&create_hash_table)
        .and_then(|_| db.execute(&create_save_table, []))
        .and_then(|_| db.execute(&create_auth_table, []))
    {
        eprintln!("Couldn't prepare local database:\n{}", err.to_string());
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
        let proj_id = generate_id(10);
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

fn open_project() -> Option<(Connection, Project)> {
    let project = load_project()?;
    let db = open_db()?;

    if !create_project_tables(&db, &project) {
        return None;
    }

    Some((db, project))
}

async fn save_tokens(
    db: &Connection,
    project: &Project,
    passwords: Vec<String>,
) -> Result<(), Error> {
    let mut tokens: Vec<AuthToken> = Vec::new();
    for remote in &project.remotes {
        //tokens.push(login_to_remote(remote.to_string()).await?)
    }
    // TODO: SAVE TOKENS TO SQLITE

    Ok(())
}

async fn login_to_remote(
    remote: String,
    credential: String,
    password_hash: String,
) -> Result<AuthToken, Error> {
    let mut map = HashMap::new();
    map.insert("credential", &credential);
    map.insert("password_hash", &password_hash);

    // TODO: replace localhost with remote when real backend is ready
    let client = reqwest::Client::new();
    let res = client
        .post(format!("http://localhost:3000/login"))
        .json(&map)
        .send()
        .await?;

    let auth_token: AuthToken = res.json().await?;
    Ok(auth_token)
}

fn get_local_user(db: &Connection) -> Option<String> {
    // TODO: GET FROM SQLITE
    db.query_one(
        "SELECT credential FROM auth WHERE token IS NULL AND remote IS NULL",
        [],
        |row| row.get::<_, String>(0),
    )
    .map_err(|_| {
        eprintln!("Please login first: rec login <username-or-email>");
    })
    .ok()
}

fn print_all_commands() {
    println!(
        "{}",
        "\n\n----------- rec - HELP -----------\n".on_bright_black()
    );
    for command in ALL_COMMANDS {
        println!(
            "\t{}\t{}\t- {}",
            command.name.yellow(),
            command.short.bright_yellow(),
            command.description
        )
    }
    println!("")
}

fn print_unknown_command(command: &str) {
    eprintln!("Unknown command: {}", command.yellow());
    let mut suggested = String::from("");
    for cmd in ALL_COMMANDS {
        if cmd.name.contains(command) {
            suggested.push_str("\n");
            suggested.push_str(&cmd.name);
        }
    }
    if !suggested.is_empty() {
        println!("Suggested existing commands: {}", suggested.cyan())
    }
}

#[tokio::main]
async fn main() {
    colored::control::set_override(true);

    #[cfg(windows)]
    colored::control::set_virtual_terminal(true).unwrap();

    let mut args: Vec<String> = env::args().collect();
    let timer = if args.len() > 1 && args[args.len() - 1] == "--time" {
        args.pop();
        Some(Instant::now())
    } else {
        None
    };
    args.remove(0);
    let Some(command) = args.first().map(|command| command.trim()) else {
        print_all_commands();
        exit(0)
    };

    match command {
        "i" | "init" => init_command(&args),
        "s" | "save" => save_command(&args),
        "ld" | "load" => load_command(&args),
        "ls" | "list" => list_command(&args),
        "ss" | "status" => status_command(&args),
        "d" | "diff" => diff_command(&args),
        "gc" | "clean" => clean_command(&args),
        "b" | "branch" => branch_command(&args),
        "m" | "merge" => merge_command(&args),
        "lg" | "login" => login_command(&args).await,
        "sy" | "sync" => sync_command(&args),
        "up" | "update" => update_command(&args),
        "rel" | "release" => release_command(&args),
        "rev" | "revert" => revert_command(&args),
        "h" | "help" | "--help" => print_all_commands(),
        _ => print_unknown_command(command),
    }

    if let Some(timer) = timer {
        println!("Command took: {} ms", timer.elapsed().as_millis())
    }
}
