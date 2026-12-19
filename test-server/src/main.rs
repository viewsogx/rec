use std::{collections::HashMap, sync::LazyLock};

use argon2::{Argon2, PasswordVerifier};
use axum::{
    Json, Router,
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};
use rec_core::utils::generate_id;

static ID: LazyLock<String> = LazyLock::new(|| generate_id(32));

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/login", post(login_handler))
        .route("/api/auth", post(auth_handler));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Listening on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

#[axum::debug_handler]
async fn login_handler(
    Query(params): Query<HashMap<String, String>>,
) -> (StatusCode, Json<String>) {
    let credential = params["credential"].clone();
    let password_hash = params["password_hash"].clone();
    let hasher = Argon2::default();
    if credential == "viewsogx"
        && hasher
            .verify_password("asd123".to_string().as_bytes(), password_hash.as_str())
            .is_ok()
    {
        return (StatusCode::OK, Json(ID.to_string()));
    }
    (
        StatusCode::UNAUTHORIZED,
        Json("Invalid credentials".to_string()),
    )
}
#[axum::debug_handler]
async fn auth_handler(Query(params): Query<HashMap<String, String>>) -> StatusCode {
    let credential = params["credential"].clone();
    let token = params["token"].clone();
    if credential == "viewsogx" && token == ID.to_string() {
        return StatusCode::OK;
    }
    StatusCode::UNAUTHORIZED
}
