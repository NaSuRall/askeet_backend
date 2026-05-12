use crate::config::AppState;
use crate::models::RegisterUser;
use axum::{Json, extract::State};
use bcrypt::{DEFAULT_COST, hash};
use serde_json::{Value, json};
use uuid::Uuid;
use axum::http::StatusCode;

pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterUser>,
) -> (StatusCode, Json<Value>) {


    let id = Uuid::new_v4();

    let hashed_password = hash(body.password, DEFAULT_COST).unwrap();

    let result = sqlx::query!(
    "INSERT INTO users (id, last_name, first_name, pseudo, email, password, phone) VALUES (?, ?, ?, ?, ?, ?, ?)",
    id,
    body.last_name,
    body.first_name,
    body.pseudo,
    body.email,
    hashed_password,
    body.phone,
)
        .execute(&state.db)
        .await;


    match result {
        Ok(_) =>(
            StatusCode::OK,
            Json(json!({
            "message": "User registered successfully",
            "status": "success"
        })),
        ),
        Err(e) =>(
            StatusCode::NOT_FOUND,
            Json(json!({ "error": e.to_string()
        })),
        )
    }
}
