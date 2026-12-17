mod commands;

use colored::Colorize;
use commands::ALL_COMMANDS;
use rec_core::models::{Config, Project};
use rec_core::utils::generate_id;
use rec_core::{DATA_DIR, clean, diff, init, list, load, revert, save, status};
use rusqlite::Connection;
use std::time::Instant;
use std::{env, fs, io, path::Path, process::exit};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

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

fn init_command(args: &[String]) {
    if args.len() > 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} init",
            "(0)".red(),
            "rec".yellow()
        );
        return;
    }

    if Path::new("rec.toml").exists() {
        println!(
            "{} {}",
            "rec project".yellow(),
            "already initialized".bright_blue()
        );
        return;
    }

    if let Err(err) = init() {
        eprintln!("Failed to initialize project:\n{}", err.to_string());
        return;
    }
    println!("{}", "Successfully initialized project.".bright_green());
}
fn status_command(args: &[String]) {
    if args.len() > 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} status",
            "(0)".red(),
            "rec".yellow()
        );
        return;
    }
    let Some((db, project)) = open_project() else {
        return;
    };

    match status(&db, &project) {
        Err(err) => {
            eprintln!("Failed to query status of project.\n{err}");
            return;
        }
        Ok(unsaved_files) => {
            if unsaved_files.len() == 0 {
                println!("{}", "0 unsaved files".cyan());
            } else {
                println!(
                    "Showing project status: {}",
                    format!("{} unsaved files", unsaved_files.len()).yellow()
                );
                for file in unsaved_files {
                    if file.created && file.changed_lines.is_empty() {
                        println!("\t{:<10}\t{:?}", "+Created".green(), file.file_name,);
                        continue;
                    } else if !file.created && file.changed_lines.is_empty() {
                        println!("\t{:<10}\t{:?}", "-Deleted".red(), file.file_name,);
                        continue;
                    }
                    let added_lines = file
                        .changed_lines
                        .iter()
                        .fold(0, |added, x| if x.added { added + 1 } else { added });
                    let removed_lines = file
                        .changed_lines
                        .iter()
                        .fold(0, |removed, x| if !x.added { removed + 1 } else { removed });
                    println!(
                        "\t{}/{:<10}\t{}",
                        format!("+{}", added_lines).green(),
                        format!("-{}", removed_lines).red(),
                        file.file_name,
                    )
                }
            }
        }
    }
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

fn validate_id(id: &String) -> bool {
    id.len() == 10 && id.bytes().all(|b| b.is_ascii_hexdigit())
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

fn create_project_tables(db: &Connection, project: &Project) -> bool {
    let project_id = project.id.as_ref().unwrap();
    let create_hash_table = format!(
        r#"CREATE TABLE IF NOT EXISTS "hashes_{project_id}" (id TEXT PRIMARY KEY, save_id TEXT NOT NULL, file_name TEXT NOT NULL, hash TEXT NOT NULL, size TEXT NOT NULL);
        CREATE INDEX IF NOT EXISTS "idx_hashes_{project_id}"
        ON "hashes_{project_id}"(hash);
        "#
    );
    let create_save_table = format!(
        r#"CREATE TABLE IF NOT EXISTS "saves_{project_id}" (id TEXT PRIMARY KEY, timestamp INTEGER NOT NULL, branch TEXT NOT NULL, comment TEXT NOT NULL, generated BOOLEAN NOT NULL DEFAULT FALSE)"#
    );

    if let Err(err) = db
        .execute_batch(&create_hash_table)
        .and_then(|_| db.execute(&create_save_table, []))
    {
        eprintln!("Couldn't prepare local database:\n{}", err.to_string());
        return false;
    }

    true
}

fn format_timestamp(timestamp_ms: i64) -> String {
    OffsetDateTime::from_unix_timestamp_nanos(timestamp_ms as i128 * 1_000_000)
        .ok()
        .and_then(|datetime| datetime.format(&Rfc3339).ok())
        .unwrap_or_else(|| timestamp_ms.to_string())
}

fn open_project() -> Option<(Connection, Project)> {
    let project = load_project()?;
    let db = open_db()?;

    if !create_project_tables(&db, &project) {
        return None;
    }

    Some((db, project))
}

fn save_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} save {}",
            "(1)".red(),
            "rec".yellow(),
            "<message>".cyan()
        );
        return;
    }

    let Some((db, project)) = open_project() else {
        return;
    };
    let large_files = match save(&db, &args[1], &project, false) {
        Ok(large_files) => large_files,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };
    println!("{}", "Project saved.".bright_green());

    if !large_files.is_empty() {
        println!("Couldn't save files over 2GB: ");

        for file in large_files {
            println!("\t{} - {} MB", file.file_name, file.size / 1_000_000)
        }
    }
}

fn clean_command(args: &[String]) {
    if args.len() != 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} load",
            "(0)".red(),
            "rec".yellow()
        );
        return;
    }

    let Some((db, project)) = open_project() else {
        return;
    };
    if let Err(error) = clean(&db, &project) {
        eprintln!("{error}");
        return;
    }
    println!("{}", "Cleanup successful".bright_green());
}

fn load_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} load {}",
            "(1)".red(),
            "rec".yellow(),
            "<save_id>".cyan()
        );
        return;
    }

    let save_id = &args[1];
    let Some((db, project)) = open_project() else {
        return;
    };
    if validate_id(save_id) {
        if let Err(error) = load(&db, save_id, &project, true) {
            eprintln!("{error}");
            return;
        }
        println!("Successfully restored save {}.", save_id.bright_green());
    } else {
        eprintln!("Specified save id is not in correct hex format!")
    }
}

fn diff_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} diff {}",
            "(1)".red(),
            "rec".yellow(),
            "<file_name>".cyan()
        );
        return;
    }

    let file_name = &args[1];
    let Some((db, project)) = open_project() else {
        return;
    };

    match diff(&db, &project, Path::new(file_name)) {
        Ok(changes) => {
            if changes.is_empty() {
                println!("No changes.");
                return;
            }
            for change in changes {
                let sign = if change.added {
                    "+".bright_green()
                } else {
                    "-".red()
                };
                let content = if change.added {
                    change.content.bright_green()
                } else {
                    change.content.red()
                };
                println!("{sign}{}: {content}", change.line_number);
            }
        }
        Err(err) => {
            eprintln!("{}\n{err}", "Error while querying diff:".red());
        }
    }
}

fn list_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} list {}",
            "(1)".red(),
            "rec".yellow(),
            "<limit>".cyan()
        );
        return;
    }

    let Ok(limit): Result<u32, _> = args[1].parse() else {
        eprintln!("Limit must be a number.");
        return;
    };
    if limit == 0 {
        eprintln!("Limit must be a positive number.");
        return;
    }

    let Some((db, project)) = open_project() else {
        return;
    };

    match list(&db, &project, limit) {
        Err(err) => {
            eprintln!("{err}")
        }
        Ok(saves) => {
            if saves.len() == 0 {
                println!("No saves found for project: {}", project.name)
            } else {
                println!(
                    "\nSAVE LOGS - {} - showing last {limit} saves\n",
                    project.name.yellow()
                );
                println!(
                    "{}",
                    format!(
                        "{:<10}  {:<24}  {:<6}  {}",
                        "id", "timestamp", "branch", "comment"
                    )
                    .red()
                );
                for save in saves {
                    let timestamp = format_timestamp(save.timestamp);
                    let comment: String = if save.comment.len() > 20 {
                        save.comment.chars().take(20).collect::<String>() + "..."
                    } else {
                        save.comment
                    };
                    println!(
                        "{:<10}  {:<24}  {:<6}  {}",
                        save.id, timestamp, save.branch, comment
                    )
                }
            }
        }
    }
}

fn branch_command(_args: &[String]) {
    todo!("Branch");
}

fn login_command(_args: &[String]) {
    todo!("Login");
}

fn merge_command(_args: &[String]) {
    todo!("Merge");
}

fn release_command(_args: &[String]) {
    todo!("Release");
}

fn update_command(_args: &[String]) {
    todo!("Update");
}

fn sync_command(_args: &[String]) {
    todo!("Sync");
}

fn push_command(_args: &[String]) {
    todo!("Push");
}

fn revert_command(args: &[String]) {
    if args.len() != 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} revert",
            "(0)".red(),
            "rec".yellow(),
        );
        return;
    }

    let Some((db, project)) = open_project() else {
        return;
    };

    match revert(&db, &project) {
        Ok(save_id) => {
            println!("Successfully restored save {}.", save_id.bright_green());
        }
        Err(error) => {
            eprintln!("{error}");
        }
    }
}
fn main() {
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
        "lg" | "login" => login_command(&args),
        "p" | "push" => push_command(&args),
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
