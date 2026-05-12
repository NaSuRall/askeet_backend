use crate::config::AppState;
use crate::handlers::survey_handler;
use crate::handlers::answer_handlers;
use axum::{Router, routing::get, routing::patch, routing::delete};
use axum::routing::post;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/survey/all", get(survey_handler::liste_all_survey))
        .route("/survey/create", post(survey_handler::create_survey))
        .route("/survey/update/{survey_id}", patch(survey_handler::update_survey))
        .route("/survey/delete/{survey_id}", delete(survey_handler::delete_survey))
        .route("/survey/{survey_id}/answer", post(answer_handlers::create_answer_for_survey))
}
