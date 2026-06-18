use crate::config::AppState;
use crate::handlers::scroll_handlers::{trigger_scroll, ws_scroll_handler};
use axum::routing::{get, post};
use axum::Router;
pub mod algo;
pub mod category;
pub mod survey;
pub mod user;

pub fn create_router() -> Router<AppState> {
    Router::new()
        .route("/api/trigger-scroll", post(trigger_scroll))
        .route("/api/ws", get(ws_scroll_handler))
        .nest(
            "/api",
            user::routes()
                .merge(survey::routes())
                .merge(category::routes())
                .merge(algo::routes()),
        )
}
