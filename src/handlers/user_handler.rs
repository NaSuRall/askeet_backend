use axum::{debug_handler, extract::State, http::{HeaderMap, StatusCode}, Json};
use axum::extract::Path;
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use crate::{config::AppState, models::user::UserResponse};
use crate::models::claim::Claims;
use chrono::NaiveDateTime;
use serde_json::{json, Value};
use uuid::Uuid;
use crate::header::header_user;
use crate::models::SurveyOption;
use crate::models::user::UpdateUserDto;

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, StatusCode> {

    let user_id = header_user(headers);

    let user = sqlx::query_as!(
    UserResponse,
    r#"
    SELECT
        id as "id: Uuid",
        last_name,
        first_name,
        pseudo,
        email,
        birth_date,
        phone,
        pp,
        subscription as "subscription: bool",
        CAST(created_at AS DATETIME) as "created_at: NaiveDateTime"
    FROM users
    WHERE id = UNHEX(REPLACE(?, '-', ''))
    "#,
    user_id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(user))
}

#[debug_handler]
pub async fn update_user(State(state): State<AppState>,headers:HeaderMap , Json(body): Json<UpdateUserDto>,) -> (StatusCode, Json<Value>) {
    let user_id_str = header_user(headers);
    let user_id = Uuid::parse_str(&user_id_str)
        .unwrap();
    let res = sqlx::query!(
        r#"UPDATE users SET pseudo =COALESCE(?, pseudo), bio = COALESCE(?, bio) WHERE id=?"#,
        body.pseudo,
        body.bio,
        user_id.as_bytes().as_slice()).execute(&state.db).await;

    match res {
        Ok(result) => {
            if result.rows_affected() == 0 {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "message": "Utilisateur non trouvé" })),
                );
            }
            (
                StatusCode::OK,
                Json(json!({
                    "rows_affected": result.rows_affected(),
                    "message": "User Updated"
                }))
            )
        },
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "message": e.to_string()
            }))
        )
    }
}