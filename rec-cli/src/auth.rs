use anyhow::{Error, anyhow};
use argon2::{Argon2, PasswordHasher};
use rec_core::models::{AuthToken, Project};
use rusqlite::Connection;
use std::collections::HashMap;

pub fn password_prompt(remote_name: &str) -> Result<String, Error> {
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
    if password.chars().any(|c| c.is_whitespace() || !c.is_ascii()) || password.len() > 32 {
        return false;
    }
    true
}

pub async fn save_tokens(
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

pub async fn login_to_remote(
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

pub fn get_local_user(db: &Connection) -> Option<String> {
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
