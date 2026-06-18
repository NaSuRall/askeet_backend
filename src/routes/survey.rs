use crate::config::AppState;
use crate::handlers::survey_handler;
use crate::handlers::answer_handlers;
use crate::handlers::user_answer_handlers;
use crate::handlers::interact_handlers;
use axum::{Router, routing::patch, routing::delete};
use axum::routing::post;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/survey", post(survey_handler::liste_survey))
        .route("/survey/create", post(survey_handler::create_survey))
        .route("/survey/update/{survey_id}", patch(survey_handler::update_survey))
        .route("/survey/delete/{survey_id}", delete(survey_handler::delete_survey))
        .route("/survey/{survey_id}/answer", post(answer_handlers::create_answer_for_survey))
        .route("/survey/{survey_id}/user/answer", post(user_answer_handlers::create_answer_user))
        .route("/survey/{survey_id}/up", post(interact_handlers::up))
        .route("/survey/{survey_id}/down", post(interact_handlers::down))
        .route("/survey/{survey_id}/repub", post(interact_handlers::repub))


}
