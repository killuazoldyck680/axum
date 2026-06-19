#![allow(missing_docs)]

use axum::{
    
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    routing::get,
    Router,
};


use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app: Router = Router::new().route("/", get(protected_handler));

    let addr = SocketAddr::from(([127,0,0,1], 3000));
    println!("Sandbox server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

    let _ = axum::serve(listener, app).await;

}

struct ApiKey(String);


impl<S> FromRequestParts<S> for ApiKey
where
    S: Send + Sync, // 1. The trait bounds sit cleanly right here
{                   // 2. Only ONE opening brace for the whole block
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        if let Some(key_value) = parts.headers.get("x-api-key") {
            if let Ok(key_str) = key_value.to_str() {
                return Ok(ApiKey(key_str.to_string()));
            }
        }

        Err(StatusCode::UNAUTHORIZED)
    }
} // 3. Only ONE closing brace at the end

async fn protected_handler(ApiKey(key): ApiKey) -> String {
    format!("Welcome, authenticated user! Your API key is: {}", key)
}