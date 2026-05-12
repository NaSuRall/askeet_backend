use crate::{config::AppState, models::AnswerOption};
use axum::http::StatusCode;
use axum::extract::{Path, State};
use axum::Json;
use serde_json::{json, Value};
use uuid::Uuid;
use axum::debug_handler;

#[debug_handler]
pub async fn create_answer_for_survey(
    State(state): State<AppState>,
    Path(survey_id): Path<Uuid>,
    Json(body): Json<AnswerOption>,
) -> (StatusCode, Json<Value>) {

    let mut tx = match state.db.begin().await {
        Ok(tx) => tx,
        Err(e) => return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "status": "error",
                "message": format!("could not start transaction: {}", e)
            })),
        ),
    };

    // Vérifier que le survey existe
    let exists: Result<(i64,), _> = sqlx::query_as(
        "SELECT COUNT(*) FROM surveys WHERE id = ?"
    )
    .bind(survey_id.as_bytes().as_slice())
    .fetch_one(&mut *tx)
    .await;

    match exists {
        Ok((0,)) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({
                    "status": "error",
                    "message": "survey not found"
                })),
            );
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "status": "error",
                    "message": e.to_string()
                })),
            );
        }
        _ => {}
    }

    // Créer l'answer
    let answer_id = Uuid::new_v4();
    let insert_answer = sqlx::query(
        "INSERT INTO answers (id, text, img) VALUES (?, ?, ?)"
    )
    .bind(answer_id.as_bytes().as_slice())
    .bind(&body.text)
    .bind(&body.img)
    .execute(&mut *tx)
    .await;

    if let Err(e) = insert_answer {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "status": "error",
                "message": format!("could not create answer: {}", e)
            })),
        );
    }

    // Lier dans la pivot survey_answer
    let pivot_id = Uuid::new_v4();
    let insert_link = sqlx::query(
        "INSERT INTO survey_answer (id, survey_id, answer_id) VALUES (?, ?, ?)"
    )
    .bind(pivot_id.as_bytes().as_slice())
    .bind(survey_id.as_bytes().as_slice())
    .bind(answer_id.as_bytes().as_slice())
    .execute(&mut *tx)
    .await;

    if let Err(e) = insert_link {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "status": "error",
                "message": format!("could not link answer to survey: {}", e)
            })),
        );
    }

    // Commit
    if let Err(e) = tx.commit().await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "status": "error",
                "message": format!("commit failed: {}", e)
            })),
        );
    }

    (
        StatusCode::CREATED,
        Json(json!({
            "status": "success",
            "message": "answer created and linked to survey",
            "answer_id": answer_id,
            "survey_answer_id": pivot_id
        })),
    )
}
