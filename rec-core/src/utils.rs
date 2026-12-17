use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::Error;
use nanoid::nanoid;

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

    // strip cwd prefix
    Ok(path)
}
