use crate::config::AppState;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::StatusCode,
    response::IntoResponse,
};

pub async fn trigger_scroll(State(state): State<AppState>) -> impl IntoResponse {
    let _ = state.scroll_tx.send("SCROLL".to_string());
    StatusCode::OK
}

pub async fn ws_scroll_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_scroll_socket(socket, state))
}

async fn handle_scroll_socket(mut socket: WebSocket, state: AppState) {
    let mut rx = state.scroll_tx.subscribe();
    while let Ok(msg) = rx.recv().await {
        if socket.send(Message::Text(msg.into())).await.is_err() {
            break;
        }
    }
}
