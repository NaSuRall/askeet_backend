pub use axum::http::HeaderMap;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use reqwest::StatusCode;
use jsonwebtoken::decode;
use crate::{header, models::Claims};

pub fn header_user(
    header: HeaderMap
) -> String {

    let auth_header = header
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED).expect("impossible de recuperer le header");

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED).expect("Impossible de recuperer le token");

    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET manquant");

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|_| StatusCode::UNAUTHORIZED).expect("jsp");

    let user_id = token_data.claims.sub;

    user_id

}
