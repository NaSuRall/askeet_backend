use crate::config::AppState;
use crate::handlers::login;
use crate::handlers::register;
use crate::handlers::user_handler;
use axum::routing::{patch, post};
use axum::{routing::get, Router};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register::register))
        .route("/login", post(login::login))
        .route("/me", get(user_handler::me))
        .route("/me", patch(user_handler::update_user))
        .route("/me/survey", get(user_handler::get_user_survey))
}
