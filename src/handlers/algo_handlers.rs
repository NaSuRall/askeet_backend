use axum::debug_handler;
use axum::extract::State;
use axum::Json;
use reqwest::StatusCode;
use crate::config::AppState;
use crate::models::AlgoRequest;
use crate::models::AlgoResponse;

#[debug_handler]
pub async fn post_algo(
    State(state): State<AppState>,
    Json(body): Json<AlgoRequest>,
) -> Result<Json<AlgoResponse>, (StatusCode, String)> {
    let result = state
        .http_client
        .post("http://127.0.0.1:8000/v1/feed")
        .json(&body)
        .send()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?
        .error_for_status()
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?
        .json::<AlgoResponse>()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;

    Ok(Json(result))
}
