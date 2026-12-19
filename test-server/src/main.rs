use std::collections::HashMap;

use axum::{Router, extract::Query, routing::post};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/login", post(login_handler));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Listening on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

#[axum::debug_handler]
async fn login_handler(Query(params): Query<HashMap<String, String>>) -> String {
    "hiii".to_string()
}
