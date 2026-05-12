use crate::config::AppState;
use crate::models::SurveyOption;
use crate::models::Survey;
use axum::{Json, extract::State};
use serde_json::{Value, json};
use uuid::Uuid;
use crate::models::CreateSurvey;
use axum::extract::Path;
use axum::debug_handler;
use axum::http::StatusCode;


pub async fn liste_all_survey(State(state): State<AppState>) ->(StatusCode, Json<Value>) {
    let surveys = sqlx::query_as::<_, Survey>(
        "SELECT id, creator_id, title, up, category_id FROM surveys"
    )
        .fetch_all(&state.db)
        .await;

    match surveys {
        Ok(surveys) => (
            StatusCode::OK,
            Json(json!({
                "status": "success",
                "data": surveys
            })),
        ),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(json!({
                "status": "error",
                "message": e.to_string()
            })),
        )
    }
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
             "meassage": "tata",
                "status": "sucess"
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
                "status": "success",
                "rows_affected": result.rows_affected(),
                "message": "survey updated"
            }))
        ),

        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(json!({
                "status": "error",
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
                    "status": "success",
                    "rows_affected": result.rows_affected(),
                    "message": "survey deleted"
                }))
            ),

            Err(e) => (
                StatusCode::OK,
                Json(json!({
                    "status": "error",
                    "message": e.to_string()
                }))
            )
        }

    }
