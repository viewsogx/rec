use anyhow::{Error, anyhow};
use argon2::{Argon2, PasswordHasher};
use rec_core::{
    DATA_DIR,
    models::{
        Credential::{self, Email, Username},
        LocalAccessToken,
    },
    utils::validate_password,
};
use reqwest::StatusCode;
use rusqlite::{Connection, params};
use rusqlite_from_row::FromRow;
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
) -> Result<LocalAccessToken, Error> {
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
        let response: HashMap<String, String> = res.json().await?;

        return Ok(LocalAccessToken {
            user_id: response["user_id"].clone(),
            remote,
            token_hash: response["token_hash"].clone(),
        });
    }
    Err(anyhow!("Failed to fetch auth token"))
}

pub fn save_auth_token(db: &Connection, auth_token: LocalAccessToken) -> Result<(), Error> {
    let query = "INSERT INTO access_tokens (user_id, remote, token_hash)
    VALUES (?, ?, ?)
    ON CONFLICT(remote) DO UPDATE SET
        user_id = excluded.user_id,
        token_hash = excluded.token_hash";
    let LocalAccessToken {
        user_id,
        remote,
        token_hash,
    } = auth_token;
    db.execute(query, params![user_id, remote, token_hash])?;
    Ok(())
}

pub fn get_local_access_token(db: &Connection, remote: &String) -> Result<LocalAccessToken, Error> {
    let query = "SELECT * FROM access_tokens WHERE remote = ?";
    let token = db.query_row(query, params![remote], LocalAccessToken::try_from_row)?;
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
    let token = get_local_access_token(db, remote)?;
    is_authorized(remote, &credential, &token).await?;
    Ok(())
}

pub async fn is_authorized(
    remote: &String,
    credential: &String,
    token: &LocalAccessToken,
) -> Result<(), Error> {
    let mut map = HashMap::new();
    map.insert("user_id", &token.user_id);
    map.insert("token_hash", &token.token_hash);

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
