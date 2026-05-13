use crate::config::AppState;
use axum::Router;
use axum::routing::post;
use crate::handlers::algo_handlers;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/algo/post", post(algo_handlers::post_algo))
}
