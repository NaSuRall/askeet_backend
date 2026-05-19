use axum::{debug_handler, extract::State, http::{HeaderMap, StatusCode}, Json};
use axum::extract::Path;
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use crate::{config::AppState, models::user::UserResponse};
use crate::models::claim::Claims;
use chrono::NaiveDateTime;
use serde_json::{json, Value};
use uuid::Uuid;
use crate::models::SurveyOption;
use crate::models::user::UpdateUserDto;

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, StatusCode> {


    let auth_header = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;


    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET manquant");
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let user_id = token_data.claims.sub;
    println!("User ID extrait du token : {}", user_id);
    // 4. Charger le user depuis la DB
    println!("TA MERE 4");
    println!("user_id = {}", user_id);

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
pub async fn update_user(State(state): State<AppState>, Path(user_id): Path<Uuid>, Json(body): Json<UpdateUserDto>,) -> (StatusCode, Json<Value>) {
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