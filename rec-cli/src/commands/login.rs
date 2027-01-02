use colored::Colorize;
use rec_core::models::Credential::{Email, Username};
use rec_core::set_local_user;
use rec_core::utils::validate_credential;
use spinoff::{Color, Spinner, spinners};

use crate::auth::{
    check_local_token, credential_prompt, get_remote_auth_token, password_prompt, save_auth_token,
    set_active_access_token,
};
use crate::project::open_project;

pub async fn login_command(args: &[String]) {
    if args.len() < 2
        || args.len() > 3
        || (args.len() == 3 && args[2] != "-l" && args[2] != "--local")
    {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} login {} {}",
            "(1-2)".red(),
            "rec".yellow(),
            "<alias>".cyan(),
            "--local".on_bright_green(),
        );
        return;
    }

    let alias = &args[1];
    let local_only = if args.len() == 3 { true } else { false };

    match validate_credential(alias) {
        Err(err) => {
            eprintln!("{err}");
            return;
        }
        Ok(alias) => {
            let Some((mut db, project)) = open_project(None) else {
                return;
            };
            if let Err(err) = set_local_user(&alias) {
                eprintln!("{err}");
                return;
            };
            match alias {
                Email(email) => {
                    eprintln!(
                        "Successfully set local alias with email: {}",
                        email.bright_green()
                    );
                }
                Username(username) => {
                    eprintln!(
                        "Successfully set local alias with username: {}",
                        username.bright_green()
                    );
                }
            }
            if !local_only && !project.remotes.is_empty() {
                for remote in &project.remotes {
                    println!("\nLogin to {}", remote.red());
                    let Ok(credential) = credential_prompt() else {
                        eprintln!("Invalid credential!");
                        return;
                    };
                    if check_local_token(&db, &remote, &credential).await.is_err() {
                        let Ok(password_hash) = password_prompt() else {
                            eprintln!("Invalid password!");
                            return;
                        };
                        let mut spinner =
                            Spinner::new(spinners::Aesthetic, "Logging in...", Color::Yellow);

                        let Ok(auth_token) =
                            get_remote_auth_token(remote.to_string(), &credential, password_hash)
                                .await
                        else {
                            spinner
                                .fail(&format!("Failed to login to remote: {}", remote.yellow()));
                            continue;
                        };
                        if let Err(err) = save_auth_token(&mut db, auth_token) {
                            spinner.fail(&format!(
                                "Failed to save auth token for remote {}: {err}",
                                remote.yellow()
                            ));
                            continue;
                        }
                        if let Err(err) = set_active_access_token(&mut db, remote, &credential) {
                            eprintln!("{err}");
                            return;
                        }

                        spinner.success(&format!("Logged in to {}", remote.yellow()));
                    } else {
                        println!("Logged in to {} with saved token", remote.yellow())
                    }
                }
            }
        }
    }
}
