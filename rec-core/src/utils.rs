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

pub fn validate_credential(input: &String) -> Result<Credential, Error> {
    //TODO
    if input.contains("@") {
        return Ok(Email(input.clone()));
    }
    if input.contains(":") {
        return Err(anyhow!("Invalid character in credential."));
    }
    return Ok(Username(input.clone()));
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
