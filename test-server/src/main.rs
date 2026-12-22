use std::{collections::HashMap, sync::LazyLock};

use argon2::{Argon2, PasswordVerifier};
use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode, header},
    routing::{get, post},
};
use rec_core::utils::generate_id;

static ID: LazyLock<String> = LazyLock::new(|| generate_id());
static ID2: LazyLock<String> = LazyLock::new(|| generate_id());

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/login", post(login_handler))
        .route("/api/auth", get(auth_handler));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3010").await.unwrap();

    println!("Listening on http://localhost:3010");

    axum::serve(listener, app).await.unwrap();
}

#[axum::debug_handler]
async fn login_handler(
    Json(params): Json<HashMap<String, String>>,
) -> (StatusCode, Json<HashMap<String, String>>) {
    let credential = params["credential"].clone();
    let password_hash = params["password_hash"].clone();
    let hasher = Argon2::default();
    let mut json = HashMap::new();

    if credential == "viewsogx"
        && hasher
            .verify_password("asd123".to_string().as_bytes(), password_hash.as_str())
            .is_ok()
    {
        json.insert("user_id".to_string(), "14viewsogx22".to_string());
        json.insert("token_hash".to_string(), ID.to_string());

        return (StatusCode::OK, Json(json));
    } else if credential == "johndoe"
        && hasher
            .verify_password("dsa321".to_string().as_bytes(), password_hash.as_str())
            .is_ok()
    {
        json.insert("user_id".to_string(), "415johndoe22".to_string());
        json.insert("token_hash".to_string(), ID2.to_string());

        return (StatusCode::OK, Json(json));
    }
    json.insert("message".to_string(), "Invalid credentials".to_string());
    (StatusCode::UNAUTHORIZED, Json(json))
}

#[axum::debug_handler]
async fn auth_handler(headers: HeaderMap) -> Result<String, StatusCode> {
    let token_hash = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if token_hash == ID.to_string() {
        return Ok("14viewsogx22".into());
    } else if token_hash == ID2.to_string() {
        return Ok("415johndoe22".into());
    };
    Err(StatusCode::UNAUTHORIZED)
}
