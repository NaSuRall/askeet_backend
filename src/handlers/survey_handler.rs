use crate::config::AppState;
use crate::handlers::algo_handlers::call_algo_service;
use crate::handlers::algo_handlers::post_algo;
use crate::models::AlgoRequest;
use crate::models::Claims;
use crate::models::SurveyOption;
use axum::http::HeaderMap;
use axum::{Json, extract::State};
use jsonwebtoken::Algorithm;
use jsonwebtoken::DecodingKey;
use jsonwebtoken::Validation;
use serde_json::{Value, json};
use jsonwebtoken::decode;
use uuid::Uuid;
use crate::models::CreateSurvey;
use axum::extract::Path;
use axum::debug_handler;
use axum::http::StatusCode;
use crate::models::Survey;

pub async fn liste_survey(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(StatusCode, Json<Value>), StatusCode> {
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

    let payload = AlgoRequest {
        user_id,
        limit: 20,
        seen_ids: vec![],
    };

    let algo_response = call_algo_service(&state, &payload)
        .await
        .map_err(|(status, _)| status)?;

    let survey_id = &algo_response.poll_ids;
    println!("{:?}", survey_id);

    let mut surveys = Vec::new();

    for id in survey_id {
        match sqlx::query_as::<_, Survey>("SELECT * FROM surveys WHERE id = ?")
            .bind(id.as_bytes().as_slice())
            .fetch_optional(&state.db)
            .await
        {
            Ok(Some(survey)) => surveys.push(survey),
            Ok(None) => eprintln!("Survey introuvable : {}", id),
            Err(e) => eprintln!("Erreur DB pour {} : {:?}", id, e),
        }
    }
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

    println!("{:?}", id);

    match survey {
        Ok(_) =>(
             StatusCode::OK,
             Json(json!({
             "meassage": "Survey created",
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
