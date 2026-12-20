use anyhow::{Error, anyhow};
use argon2::{Argon2, PasswordHasher};
use rec_core::{DATA_DIR, models::AuthToken, utils::validate_password};
use reqwest::StatusCode;
use rusqlite::Connection;
use std::{collections::HashMap, fs};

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

pub async fn get_auth_token(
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
        .post(format!("http://localhost:3000/api/login"))
        .json(&map)
        .send()
        .await?;

    let token: String = res.json().await?;

    Ok(AuthToken {
        remote,
        credential,
        token,
    })
}

pub async fn is_authorized(remote: String, credential: String, token: String) -> Result<(), Error> {
    let mut map = HashMap::new();
    map.insert("credential", &credential);
    map.insert("token", &token);

    // TODO: replace localhost with remote when real backend is ready
    let client = reqwest::Client::new();
    let res = client
        .post(format!("http://localhost:3000/api/login"))
        .json(&map)
        .send()
        .await?;

    let result: StatusCode = res.status();
    if result.is_success() {
        return Ok(());
    }
    Err(anyhow!("Bad auth token for {remote} as {credential}"))
}

pub fn get_local_user(db: &Connection) -> Result<String, Error> {
    Ok(fs::read_to_string(DATA_DIR.join("USER"))?)
}
