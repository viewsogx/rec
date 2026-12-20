use colored::Colorize;
use rec_core::models::Credential::{Email, Username};
use rec_core::set_local_user;
use rec_core::utils::validate_credential;
use rusqlite::params;
use std::collections::HashMap;

use crate::auth::password_prompt;
use crate::project::open_project;

pub async fn login_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} login {}",
            "(1-2)".red(),
            "rec".yellow(),
            "<username-or-email>".cyan(),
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
            let Some((db, project)) = open_project() else {
                return;
            };
            if !project.remotes.is_empty() {
                let mut password_hashes = HashMap::with_capacity(project.remotes.len());
                for remote in &project.remotes {
                    match password_prompt(&remote) {
                        Err(err) => {
                            eprintln!("{err}");
                            return;
                        }
                        Ok(password_hash) => {
                            password_hashes.insert(remote, password_hash);
                        }
                    }
                }

            // LOCAL ONLY
            } else {
                if let Err(err) = set_local_user(&db, &credential) {
                    eprintln!("{err}");
                    return;
                };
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
