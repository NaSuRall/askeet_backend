use crate::{config::AppState};
use axum::{Router, routing::get};
use axum::routing::{patch, post};
use crate::handlers::register;
use crate::handlers::login;
use crate::handlers::user_handler;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/user", get(list_users))
        .route("/user/{id}", get(get_user))
        .route("/register", post(register::register))
        .route("/login", post(login::login))
        .route("/me", get(user_handler::me))
        .route("/me/{id}", patch(user_handler::update_user))
}

// Utilisation du Model User avec le <User>
async fn list_users() -> &'static str {
    "Liste des utilisateurs"
}

async fn get_user() -> &'static str {
    "Détails d’un utilisateur"
}


