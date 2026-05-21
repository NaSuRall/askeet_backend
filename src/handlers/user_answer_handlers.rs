use axum::{Json, extract::{Path, State}, http::HeaderMap};
use reqwest::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;
use crate::{config::AppState, header::header_user, models::survey::SurveyAnswerUser};

pub async fn create_answer_user(
      State(state): State<AppState>,
      Path(survey_id): Path<Uuid>,
      headers: HeaderMap,
      Json(body): Json<SurveyAnswerUser>
) -> ( StatusCode, Json<Value>) {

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

    // Le front envoie l'answer_id (table answers). On résout ici l'id de la
    // pivot survey_answer pour le couple (survey_id, answer_id).
    let survey_answer_id: Uuid = match sqlx::query_scalar(
        "SELECT id FROM survey_answer WHERE survey_id = ? AND answer_id = ?",
    )
    .bind(survey_id.as_bytes().as_slice())
    .bind(body.answer_id.as_bytes().as_slice())
    .fetch_optional(&state.db)
    .await
    {
        Ok(Some(id)) => id,
        Ok(None) => return (
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Réponse introuvable pour ce sondage" })),
        ),
        Err(e) => return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "err": e.to_string() })),
        ),
    };

    let user_answer_id = Uuid::new_v4();
    let res = sqlx::query("INSERT INTO user_answer (id, survey_answer_id, user_id, survey_id ) VALUES ( ?, ?, ?, ?)")
        .bind(user_answer_id.as_bytes().as_slice())
        .bind(survey_answer_id.as_bytes().as_slice())
        .bind(user_id.as_bytes().as_slice())
        .bind(survey_id.as_bytes().as_slice())
        .execute(&state.db)
        .await;

    match res {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({ "message": "ok" })),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "err": e.to_string() })),
        ),
    }
}
