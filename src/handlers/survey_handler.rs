use crate::config::AppState;
use crate::handlers::algo_handlers::call_algo_service;
use crate::models::AlgoRequest;
use crate::models::FeedQuery;
use crate::models::Answer;
use crate::models::Author;
use crate::models::SurveyOption;
use axum::http::HeaderMap;
use axum::{Json, extract::State};
use serde_json::{Value, json};
use uuid::Uuid;
use crate::models::CreateSurvey;
use axum::extract::Path;
use axum::debug_handler;
use axum::http::StatusCode;
use crate::models::Survey;
use crate::header::header_user;


pub async fn liste_survey(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Option<Json<FeedQuery>>,
) -> Result<(StatusCode, Json<Value>), StatusCode> {

    let user_id = header_user(headers)?;

    // Corps optionnel : si le front n'envoie rien, on retombe sur les valeurs
    // par défaut (seen_ids vide, limit 20).
    let query = body.map(|Json(q)| q).unwrap_or_default();

    let payload = AlgoRequest {
        user_id,
        // L'algo (FeedRequest) impose 1 <= limit <= 50.
        limit: query.limit.clamp(1, 50),
        seen_ids: query.seen_ids,
    };

    let algo_response = call_algo_service(&state, &payload)
        .await
        .map_err(|(status, _)| status)?;

    // let survey_id = &algo_response.poll_ids;

    let mut surveys = Vec::new();

    for id in &algo_response.poll_ids {

            // Récuperer les surveys
            let survey = match sqlx::query_as::<_, Survey>("SELECT * FROM surveys WHERE id = ?")
                .bind(id.as_bytes().as_slice())
                .fetch_optional(&state.db)
                .await
            {
                Ok(Some(s)) => s,
                Ok(None) => {
                    println!("Survey introuvable : {}", id);
                    continue;
                }
                Err(e) => {
                    println!("Erreur DB pour survey {} : {:?}", id, e);
                    continue;
                }
            };

            // recuperer l'author du sondage c'est info de pp pseudo id
            let author = match sqlx::query_as::<_, Author>("SELECT id, pseudo, pp FROM users WHERE id = ?")
                .bind(survey.creator_id.as_bytes().as_slice())
                .fetch_optional(&state.db)
                .await
            {
                Ok(Some(a)) => a,
                Ok(None) => {
                    println!("Auteur introuvable pour survey {}", id);
                    continue;
                }
                Err(e) => {
                    println!("Erreur DB pour users de {} : {:?}", id, e);
                    continue;
                }
            };

            // récuperer les answer_id de la table pivot // query_scalar sert a recuperer un seul element de la column
            let answers_id: Vec<Uuid> = match sqlx::query_scalar(
                "SELECT answer_id FROM survey_answer WHERE survey_id = ?",
            )
            .bind(id.as_bytes().as_slice())
            .fetch_all(&state.db)
            .await
            {
                Ok(a) => a,
                Err(e) => {
                    println!("Erreur DB pour answers de {} : {:?}", id, e);
                    Vec::new()
                }
            };

            // on recupere les answer grace a l'id de la table pivot recuperer au dessus
            let mut answers: Vec<Answer> = Vec::new();
            for aid in &answers_id {
                match sqlx::query_as::<_, Answer>("SELECT * FROM answers WHERE id = ?")
                    .bind(aid.as_bytes().as_slice())
                    .fetch_optional(&state.db)
                    .await
                {
                    Ok(Some(a)) => answers.push(a),
                    Ok(None) => eprintln!("Answer introuvable : {}", aid),
                    Err(e) => eprintln!("Erreur DB pour answer {} : {:?}", aid, e),
                }
            }

            // envoie du json avec les surveys et leurs answers
            surveys.push(json!({
                "survey": survey,
                "answers": answers,
                "creator": author
            }));
        }

        // on return le json
    Ok((
        StatusCode::OK,
        Json(json!({
            "surveys": surveys
        })),
    ))
}

pub async fn create_survey(State(state): State<AppState>, Json(body): Json<CreateSurvey>) -> (StatusCode,Json<Value>) {

    let id = Uuid::new_v4();

    let survey = sqlx::query(
        "INSERT INTO surveys (id,creator_id, title, img, category_id) VALUES (?, ?, ?, ?, ?)"
    )
        .bind(id.as_bytes().as_slice())
        .bind(body.creator_id)
        .bind(body.title)
        .bind(body.img)
        .bind(body.category_id)
        .execute(&state.db)
        .await;

    match survey {
        Ok(_) =>(
             StatusCode::OK,
             Json(json!({
             "message": "Survey created",
             "survey_id": id.to_string()
            })),
         ),
        Err(e) =>(
             StatusCode::NOT_FOUND,
             Json(json!({ "status": e.to_string()
            }))
        )
    }

}

#[debug_handler]
pub async fn update_survey(
        State(state): State<AppState>,
        Path(survey_id): Path<Uuid>,
        Json(body): Json<SurveyOption>,
    ) -> (StatusCode, Json<Value>) {

    let res = sqlx::query!(
        r#"UPDATE surveys SET
            title = COALESCE(?, title),
            img = COALESCE(?, img)
            WHERE id = ?
        "#,
        body.title,
        body.img,
        survey_id.as_bytes().as_slice()
        )
        .execute(&state.db)
        .await;

    match res {
        Ok(result) => (
            StatusCode::OK,
            Json(json!({
                "rows_affected": result.rows_affected(),
                "message": "Survey updated"
            }))
        ),

        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(json!({
                "message": e.to_string()
            }))
        )
    }

}


pub async fn delete_survey(
        State(state): State<AppState>,
        Path(survey_id): Path<Uuid>
    ) -> (StatusCode, Json<Value>) {
        let res = sqlx::query!(
           r#"DELETE FROM surveys WHERE id = ?"#,
            survey_id
        ).execute(&state.db)
        .await;

        match res {
            Ok(result) => (
                StatusCode::OK,
                Json(json!({
                    "rows_affected": result.rows_affected(),
                    "message": "Survey deleted"
                }))
            ),

            Err(e) => (
                StatusCode::OK,
                Json(json!({
                    "message": e.to_string()
                }))
            )
        }

    }
