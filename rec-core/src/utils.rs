use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Error, anyhow};
use nanoid::nanoid;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::models::Credential::{self, Email, Username};

pub fn format_timestamp(timestamp_ms: i64) -> String {
    OffsetDateTime::from_unix_timestamp_nanos(timestamp_ms as i128 * 1_000_000)
        .ok()
        .and_then(|datetime| datetime.format(&Rfc3339).ok())
        .unwrap_or_else(|| timestamp_ms.to_string())
}

pub fn validate_id(id: &String) -> bool {
    id.len() == 10 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn validate_password(password: &String) -> bool {
    if password.chars().any(|c| c.is_whitespace() || !c.is_ascii()) || password.len() > 32 {
        return false;
    }
    true
}

/// Upon providing a string, it checks if it's a username or an email, validates it accordingly and returns the corresponding enum: Credential(Email | Username)
pub fn validate_credential(input: &String) -> Result<Credential, Error> {
    let input = input.clone();
    let parts: Vec<&str> = input.split('@').collect();

    // USERNAME
    if parts.len() != 2 {
        let chars: Vec<char> = input.chars().collect();
        let valid_username = chars.len() >= 3
            && chars.len() <= 24
            && chars[0].is_ascii_alphanumeric()
            && chars[chars.len() - 1].is_ascii_alphanumeric()
            && chars
                .iter()
                .all(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-');
        if !valid_username {
            return Err(anyhow!("Invalid username."));
        }
        return Ok(Username(input));
    }

    // EMAIL
    let (local, domain) = (parts[0], parts[1]);
    let valid_email = !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !input.chars().any(char::is_whitespace);
    if !valid_email {
        return Err(anyhow!("Invalid email."));
    }
    Ok(Email(input))
}

pub fn get_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}
pub fn generate_id(len: u8) -> String {
    const HEX: [char; 16] = [
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
    ];

    nanoid!(len as usize, &HEX)
}

pub fn normalize_path(path: &Path) -> Result<String, Error> {
    let path = path.canonicalize()?.to_string_lossy().replace('\\', "/");

    let path = if let Some(path) = path.strip_prefix("//?/UNC/") {
        format!("//{path}")
    } else if let Some(path) = path.strip_prefix("//?/") {
        path.to_string()
    } else {
        path
    };

    // TODO: strip cwd prefix
    Ok(path)
}
