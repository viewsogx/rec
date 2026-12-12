use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use nanoid::nanoid;

pub fn get_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
pub fn generate_id(len: u8) -> String {
    const HEX: [char; 16] = [
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
    ];

    nanoid!(len as usize, &HEX)
}

pub fn normalize_path(path: &Path) -> String {
    let path = &path.to_string_lossy();
    let path = path
        .strip_prefix(r"\\?\")
        .or_else(|| path.strip_prefix(r"\\?\UNC\"))
        .unwrap_or(path);

    path.replace('\\', "/")
        .replace(r#"\"#, "/")
        .trim_start_matches("./")
        .to_string()
}
