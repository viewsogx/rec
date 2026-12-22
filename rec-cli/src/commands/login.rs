use colored::Colorize;
use rec_core::models::Credential::{Email, Username};
use rec_core::set_local_user;
use rec_core::utils::validate_credential;
use spinoff::{Color, Spinner, spinners};

use crate::auth::{check_local_token, get_remote_auth_token, password_prompt, save_auth_token};
use crate::project::open_project;

pub async fn login_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} login {}",
            "(1)".red(),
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
                                let mut spinner = Spinner::new(
                                    spinners::Aesthetic,
                                    "Logging in...",
                                    Color::Yellow,
                                );

                                let Ok(auth_token) = get_remote_auth_token(
                                    remote.to_string(),
                                    &credential,
                                    password_hash,
                                )
                                .await
                                else {
                                    spinner.fail(&format!("Failed to login to remote: {remote}"));
                                    return;
                                };
                                if let Err(err) = save_auth_token(&db, auth_token) {
                                    spinner.fail(&format!(
                                        "Failed to save auth token for remote: {remote} ({err})"
                                    ));

                                    return;
                                }
                                spinner.success("");
                            }
                        }
                    }
                }
            }
            if let Err(err) = set_local_user(&credential) {
                eprintln!("{err}");
                return;
            };
            match credential {
                Email(email) => {
                    eprintln!(
                        "Successfully logged in with email: {}",
                        email.bright_green()
                    );
                }
                Username(username) => {
                    eprintln!(
                        "Successfully logged in with username: {}",
                        username.bright_green()
                    );
                }
            }
        }
    }
}
