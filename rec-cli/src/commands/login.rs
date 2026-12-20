use colored::Colorize;
use rec_core::models::Credential::{Email, Username};
use rec_core::set_local_user;
use rec_core::utils::validate_credential;

use crate::auth::{check_local_token, get_remote_auth_token, password_prompt, save_auth_token};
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
                for remote in &project.remotes {
                    if check_local_token(&db, &remote, &credential).await.is_err() {
                        match password_prompt(&remote) {
                            Err(err) => {
                                eprintln!("{err}");
                                return;
                            }
                            Ok(password_hash) => {
                                let Ok(auth_token) = get_remote_auth_token(
                                    remote.to_string(),
                                    &credential,
                                    password_hash,
                                )
                                .await
                                else {
                                    eprintln!("Failed to login to remote: {remote}");
                                    return;
                                };
                                if let Err(err) = save_auth_token(&db, auth_token) {
                                    eprintln!(
                                        "Failed to save auth token for remote: {remote} ({err})"
                                    );
                                    return;
                                }
                            }
                        }
                    }
                }

            // LOCAL ONLY
            } else {
                if let Err(err) = set_local_user(&credential) {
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
