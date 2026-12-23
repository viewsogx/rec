use anyhow::{Error, anyhow};
use argon2::{Argon2, PasswordHasher};
use rec_core::{
    DATA_DIR,
    models::{
        Credential::{self, Email, Username},
        LocalAccessToken,
    },
    utils::{validate_credential, validate_password},
};
use reqwest::Client;
use rusqlite::{Connection, params};
use rusqlite_from_row::FromRow;
use std::{collections::HashMap, fs, io::Write, sync::LazyLock, time::Duration};

static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .user_agent(concat!("rec/", env!("CARGO_PKG_VERSION")))
        .build()
        .expect("failed to build HTTP client")
});

pub fn password_prompt(remote_name: &str) -> Result<String, Error> {
    let prompt = format!("Type password for remote ({remote_name}): ");
    let password = rpassword::prompt_password(prompt)?;
    validate_password(&password)?;
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

pub fn credential_prompt(remote_name: &str) -> Result<Credential, Error> {
    print!("Type credential for remote ({remote_name}): ");
    std::io::stdout().flush().unwrap();

    let mut credential = String::new();
    std::io::stdin().read_line(&mut credential).unwrap();

    Ok(validate_credential(&credential.trim().to_string())?)
}

pub fn save_auth_token(db: &mut Connection, auth_token: LocalAccessToken) -> Result<(), Error> {
    let tx = db.transaction()?;
    let LocalAccessToken {
        user_id,
        remote,
        token_hash,
        credential,
    } = auth_token;
    let set_all_inactive = "UPDATE access_tokens SET active = 0 WHERE remote = ?;";
    let query = "INSERT INTO access_tokens (user_id, remote, token_hash, credential, active)
    VALUES (?, ?, ?, ?, ?)
    ON CONFLICT(remote, credential) DO UPDATE SET
        user_id = excluded.user_id,
        token_hash = excluded.token_hash;
        ";
    tx.execute(set_all_inactive, params![remote])?;
    tx.execute(
        query,
        params![user_id, remote, token_hash, credential, true],
    )?;

    tx.commit()?;
    Ok(())
}

pub fn set_active_access_token(
    db: &mut Connection,
    remote: &String,
    credential: &Credential,
) -> Result<(), Error> {
    let tx = db.transaction()?;
    let credential = match credential {
        Email(c) | Username(c) => c,
    };

    let set_all_inactive = "UPDATE access_tokens SET active = 0 WHERE remote = ?;";
    let query = "UPDATE access_tokens SET active = 1 WHERE remote = ? AND credential = ?";

    tx.execute(set_all_inactive, [remote])?;
    tx.execute(query, [remote, credential])?;

    tx.commit()?;

    Ok(())
}

pub fn get_local_access_token(
    db: &Connection,
    remote: &String,
    credential: &Credential,
) -> Result<LocalAccessToken, Error> {
    let credential = match credential {
        Email(c) | Username(c) => c,
    };
    let query = "SELECT * FROM access_tokens WHERE remote = ? AND credential = ?";
    let token = db.query_row(
        query,
        params![remote, credential],
        LocalAccessToken::try_from_row,
    )?;
    Ok(token)
}

pub async fn check_local_token(
    db: &Connection,
    remote: &String,
    credential: &Credential,
) -> Result<(), Error> {
    let token = get_local_access_token(db, remote, credential)?;
    is_authorized(&token).await?;
    Ok(())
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

    let res = CLIENT
        .post(format!("https://{remote}/api/login"))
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
            credential,
        });
    }
    Err(anyhow!("Failed to fetch auth token"))
}

pub async fn is_authorized(token: &LocalAccessToken) -> Result<String, Error> {
    let res = CLIENT
        .get(format!("https://{}/api/auth", token.remote))
        .bearer_auth(&token.token_hash)
        .send()
        .await;
    match res {
        Err(_) => {
            return Err(anyhow!(
                "Unexpected error occurred during authorization ({})",
                token.remote
            ));
        }
        Ok(res) => {
            if res.status().is_success() {
                let user_id = res.text().await?;
                return Ok(user_id);
            }
            return Err(anyhow!("Bad auth token ({})", token.remote));
        }
    };
}

pub fn get_local_user() -> Result<String, Error> {
    Ok(fs::read_to_string(DATA_DIR.join("ALIAS"))?)
}
