use crate::header::header_user;
use crate::models::claim::Claims;
use crate::models::user::UpdateUserDto;
use crate::models::{Survey, SurveyOption};
use crate::{config::AppState, models::user::UserResponse};
use axum::extract::Path;
use axum::{
    debug_handler,
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::NaiveDateTime;
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde_json::{json, Value};
use uuid::Uuid;

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, StatusCode> {
    let user_id = header_user(headers)?;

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
pub async fn update_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UpdateUserDto>,
) -> (StatusCode, Json<Value>) {
    let user_id_str = match header_user(headers) {
        Ok(uid) => uid,
        Err(status) => return (status, Json(json!({ "message": "Non autorisé" }))),
    };
    let user_id = match Uuid::parse_str(&user_id_str) {
        Ok(uid) => uid,
        Err(_) => return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Token invalide" })),
        ),
    };
    let res = sqlx::query!(
        r#"UPDATE users SET pseudo =COALESCE(?, pseudo), bio = COALESCE(?, bio) WHERE id=?"#,
        body.pseudo,
        body.bio,
        user_id.as_bytes().as_slice()
    )
    .execute(&state.db)
    .await;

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
                })),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "message": e.to_string()
            })),
        ),
    }
}

#[debug_handler]
pub async fn get_user_survey(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    let user_id_str = match header_user(headers) {
        Ok(uid) => uid,
        Err(status) => return (status, Json(json!({ "message": "Non autorisé" }))),
    };
    let user_id = match Uuid::parse_str(&user_id_str) {
        Ok(uid) => uid,
        Err(_) => return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Token invalide" })),
        ),
    };

    let res = sqlx::query_as::<_, Survey>("SELECT * FROM surveys WHERE creator_id = ?")
        .bind(user_id.as_bytes().as_slice())
        .fetch_all(&state.db)
        .await;

    match res {
        Ok(result) => (
            StatusCode::OK,
            Json(json!({
                "surveys_user": result
            })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "message": e.to_string()
            })),
        ),
    }
}
