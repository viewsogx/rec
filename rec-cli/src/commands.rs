use colored::Colorize;
use rec_core::models::Credential::{Email, Username};
use rec_core::utils::{format_timestamp, validate_credential, validate_id};
use rec_core::{clean, diff, init, list, load, revert, save, status};
use std::path::Path;

use crate::{get_local_user, open_project, save_tokens, show_password_prompt};

pub fn init_command(args: &[String]) {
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
pub fn status_command(args: &[String]) {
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

pub fn save_command(args: &[String]) {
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
    let Some(user) = get_local_user(&db) else {
        return;
    };
    let large_files = match save(&db, &args[1], &project, false, user) {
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

pub fn clean_command(args: &[String]) {
    if args.len() != 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} clean",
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

pub fn load_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} load {}",
            "(1)".red(),
            "rec".yellow(),
            "<save_id>".cyan()
        );
        return;
    }

    let Some((db, project)) = open_project() else {
        return;
    };
    let Some(user) = get_local_user(&db) else {
        return;
    };
    let save_id = &args[1];

    if validate_id(save_id) {
        if let Err(error) = load(&db, save_id, &project, true, user) {
            eprintln!("{error}");
            return;
        }
        println!("Successfully restored save {}.", save_id.bright_green());
    } else {
        eprintln!("Specified save id is not in correct hex format!")
    }
}

pub fn diff_command(args: &[String]) {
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

pub fn list_command(args: &[String]) {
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
                    let comment: String = if save.comment.len() > 30 {
                        save.comment.chars().take(30).collect::<String>() + "..."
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

pub fn branch_command(_args: &[String]) {
    todo!("Branch");
}

pub async fn login_command(args: &[String]) {
    if args.len() < 2
        || args.len() > 3
        || args[1] == "--local"
        || (args.len() > 2 && args[2] != "--local")
    {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} login {} {}",
            "(1-2)".red(),
            "rec".yellow(),
            "<username-or-email>".cyan(),
            "--local".on_bright_green()
        );
        return;
    }

    let cred = &args[1];

    match validate_credential(cred) {
        Err(err) => {
            eprintln!("{err}");
            return;
        }
        Ok(credential) => {
            if args.len() != 3 {
                let Some((db, project)) = open_project() else {
                    return;
                };
                let mut passwords = Vec::with_capacity(project.remotes.len());
                for remote in &project.remotes {
                    passwords.push(show_password_prompt(Some(&remote)))
                }
                if let Err(err) = save_tokens(&db, &project, passwords).await {
                    eprintln!("{err}");
                    return;
                }
            // LOCAL ONLY
            } else {
                // TODO: SAVE TO SQLITE (remote:NULL, bearer:credential, token:NULL)
            }
            match credential {
                Email(email) => {
                    println!(
                        "Successfully logged in with email: {}",
                        email.bright_green()
                    );
                }
                Username(username) => {
                    println!(
                        "Successfully logged in with username: {}",
                        username.bright_green()
                    );
                }
            }
        }
    }
}

pub fn merge_command(_args: &[String]) {
    todo!("Merge");
}

pub fn release_command(_args: &[String]) {
    todo!("Release");
}

pub fn update_command(_args: &[String]) {
    todo!("Update");
}

pub fn sync_command(_args: &[String]) {
    todo!(
        "Sync: try to sync with all remotes or specify one in the args to only sync with that one"
    );
}

pub fn revert_command(args: &[String]) {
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
    let Some(user) = get_local_user(&db) else {
        return;
    };
    match revert(&db, &project, user) {
        Ok(save_id) => {
            println!("Successfully restored save {}.", save_id.bright_green());
        }
        Err(error) => {
            eprintln!("{error}");
        }
    }
}

pub struct Command {
    pub name: &'static str,
    pub short: &'static str,
    pub description: &'static str,
}

pub const ALL_COMMANDS: &[Command] = &[
    Command {
        name: "init",
        short: "i",
        description: "Initializes a rec project in the current working directory",
    },
    Command {
        name: "status",
        short: "ss",
        description: "Displays the current repository status and modified files",
    },
    Command {
        name: "save",
        short: "s",
        description: "Saves the current changes as a new commit",
    },
    Command {
        name: "list",
        short: "ls",
        description: "Displays the commit history of the repository",
    },
    Command {
        name: "diff",
        short: "d",
        description: "Shows the differences between working files and saved changes",
    },
    Command {
        name: "branch",
        short: "b",
        description: "Lists, creates, or switches between repository branches",
    },
    Command {
        name: "load",
        short: "ld",
        description: "Restores the working directory to a previously saved commit",
    },
    Command {
        name: "merge",
        short: "m",
        description: "Merges changes from another branch into the current branch",
    },
    Command {
        name: "login",
        short: "lg",
        description: "Authenticates the user with the remote repository service (username OR email). Use --local flag to only set local credential",
    },
    Command {
        name: "sync",
        short: "sy",
        description: "Clones a remote repository or pulls the latest changes into the local repository",
    },
    Command {
        name: "help",
        short: "h",
        description: "Prints the help screen",
    },
    Command {
        name: "update",
        short: "up",
        description: "Checks for updates for the rec CLI",
    },
    Command {
        name: "release",
        short: "rel",
        description: "Creates and pushes a release to a specified remote",
    },
    Command {
        name: "clean",
        short: "gc",
        description: "Runs the garbage collector and cleans up orphaned file saves",
    },
    Command {
        name: "revert",
        short: "rev",
        description: "Revert changes to the last save",
    },
];
