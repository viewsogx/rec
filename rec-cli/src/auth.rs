use anyhow::{Error, anyhow};
use argon2::{Argon2, PasswordHasher};
use rec_core::{
    DATA_DIR,
    models::{
        AuthToken,
        Credential::{self, Email, Username},
    },
    utils::validate_password,
};
use reqwest::StatusCode;
use rusqlite::{Connection, params};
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

pub async fn get_remote_auth_token(
    remote: String,
    credential: &Credential,
    password_hash: String,
) -> Result<AuthToken, Error> {
    let credential = match credential {
        Email(c) | Username(c) => c.to_string(),
    };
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
    let status = res.status();
    if status.is_success() {
        let token: String = res.json().await?;

        return Ok(AuthToken {
            remote,
            credential,
            token,
        });
    }
    Err(anyhow!("Failed to fetch auth token"))
}

pub fn save_auth_token(db: &Connection, auth_token: AuthToken) -> Result<(), Error> {
    let query = "REPLACE INTO auth (remote, credential, token) VALUES (?, ?, ?)";
    let AuthToken {
        remote,
        credential,
        token,
    } = auth_token;
    db.execute(query, params![remote, credential, token])?;
    Ok(())
}

pub fn get_local_auth_token(
    db: &Connection,
    remote: &String,
    credential: &String,
) -> Result<String, Error> {
    let query = "SELECT token FROM auth WHERE remote = ? AND credential = ?";
    let token: String = db.query_one(query, params![remote, credential], |row| row.get(0))?;
    Ok(token)
}

pub async fn check_local_token(
    db: &Connection,
    remote: &String,
    credential: &Credential,
) -> Result<(), Error> {
    let credential = match credential {
        Email(c) | Username(c) => c.to_string(),
    };
    let token = get_local_auth_token(db, remote, &credential)?;
    is_authorized(remote, &credential, &token).await?;
    Ok(())
}

pub async fn is_authorized(
    remote: &String,
    credential: &String,
    token: &String,
) -> Result<(), Error> {
    let mut map = HashMap::new();
    map.insert("credential", &credential);
    map.insert("token", &token);

    // TODO: replace localhost with remote when real backend is ready
    let client = reqwest::Client::new();
    let res = client
        .post(format!("http://localhost:3000/api/auth"))
        .json(&map)
        .send()
        .await?;

    let result: StatusCode = res.status();
    if result.is_success() {
        return Ok(());
    }
    Err(anyhow!("Bad auth token for {remote} as {credential}"))
}

pub fn get_local_user() -> Result<String, Error> {
    Ok(fs::read_to_string(DATA_DIR.join("USER"))?)
}
