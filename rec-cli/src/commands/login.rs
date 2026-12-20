use colored::Colorize;
use rec_core::models::Credential::{Email, Username};
use rec_core::utils::validate_credential;
use std::collections::HashMap;

use crate::auth::password_prompt;
use crate::project::open_project;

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
