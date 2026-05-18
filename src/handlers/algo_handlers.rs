use axum::debug_handler;
use axum::extract::State;
use axum::Json;
use reqwest::StatusCode;
use crate::config::AppState;
use crate::models::AlgoRequest;
use crate::models::AlgoResponse;


pub async fn call_algo_service(
    state: &AppState,
    body: &AlgoRequest,
) -> Result<AlgoResponse, (StatusCode, String)> {
    let url = format!("{}/v1/feed", state.algo_base_url);
    state
        .http_client
        .post(&url)
        .json(body)
        .send()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?
        .error_for_status()
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?
        .json::<AlgoResponse>()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))
}

// Le handler devient un simple wrapper
#[debug_handler]
pub async fn post_algo(
    State(state): State<AppState>,
    Json(body): Json<AlgoRequest>,
) -> Result<Json<AlgoResponse>, (StatusCode, String)> {
    let result = call_algo_service(&state, &body).await?;
    Ok(Json(result))
}
