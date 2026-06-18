use axum::{Json, extract::{Path, State}, http::HeaderMap};
use reqwest::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;
use crate::{config::AppState, header::header_user};

pub async fn up(
    State(state): State<AppState>,
    Path(survey_id): Path<Uuid>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    let user_id_str = match header_user(headers) {
        Ok(uid) => uid,
        Err(status) => return (status, Json(json!({ "message": "Non autorisé" }))),
    };
    let user_id = match Uuid::parse_str(&user_id_str) {
        Ok(uid) => uid,
        Err(_) => return (StatusCode::UNAUTHORIZED, Json(json!({ "message": "Token invalide" }))),
    };

    let existing: Option<String> = match sqlx::query_scalar(
        "SELECT `type` FROM votes WHERE user_id = ? AND poll_id = ?"
    )
    .bind(user_id.as_bytes().as_slice())
    .bind(survey_id.as_bytes().as_slice())
    .fetch_optional(&state.db)
    .await
    {
        Ok(v) => v,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() }))),
    };

    match existing.as_deref() {
        None => {
            let vote_id = Uuid::new_v4();
            if let Err(e) = sqlx::query(
                "INSERT INTO votes (id, user_id, poll_id, `type`) VALUES (?, ?, ?, 'up')"
            )
            .bind(vote_id.as_bytes().as_slice())
            .bind(user_id.as_bytes().as_slice())
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            if let Err(e) = sqlx::query("UPDATE surveys SET up = up + 1 WHERE id = ?")
                .bind(survey_id.as_bytes().as_slice())
                .execute(&state.db)
                .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            (StatusCode::OK, Json(json!({ "message": "liked", "action": "up" })))
        }
        Some("up") => {
            if let Err(e) = sqlx::query(
                "DELETE FROM votes WHERE user_id = ? AND poll_id = ?"
            )
            .bind(user_id.as_bytes().as_slice())
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            if let Err(e) = sqlx::query(
                "UPDATE surveys SET up = GREATEST(up - 1, 0) WHERE id = ?"
            )
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            (StatusCode::OK, Json(json!({ "message": "unliked", "action": "removed" })))
        }
        Some("down") => {
            if let Err(e) = sqlx::query(
                "UPDATE votes SET `type` = 'up' WHERE user_id = ? AND poll_id = ?"
            )
            .bind(user_id.as_bytes().as_slice())
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            if let Err(e) = sqlx::query(
                "UPDATE surveys SET up = up + 1, down = GREATEST(down - 1, 0) WHERE id = ?"
            )
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            (StatusCode::OK, Json(json!({ "message": "switched to up", "action": "up" })))
        }
        _ => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "message": "État inconnu" }))),
    }
}

pub async fn down(
    State(state): State<AppState>,
    Path(survey_id): Path<Uuid>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    let user_id_str = match header_user(headers) {
        Ok(uid) => uid,
        Err(status) => return (status, Json(json!({ "message": "Non autorisé" }))),
    };
    let user_id = match Uuid::parse_str(&user_id_str) {
        Ok(uid) => uid,
        Err(_) => return (StatusCode::UNAUTHORIZED, Json(json!({ "message": "Token invalide" }))),
    };

    let existing: Option<String> = match sqlx::query_scalar(
        "SELECT `type` FROM votes WHERE user_id = ? AND poll_id = ?"
    )
    .bind(user_id.as_bytes().as_slice())
    .bind(survey_id.as_bytes().as_slice())
    .fetch_optional(&state.db)
    .await
    {
        Ok(v) => v,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() }))),
    };

    match existing.as_deref() {
        None => {
            let vote_id = Uuid::new_v4();
            if let Err(e) = sqlx::query(
                "INSERT INTO votes (id, user_id, poll_id, `type`) VALUES (?, ?, ?, 'down')"
            )
            .bind(vote_id.as_bytes().as_slice())
            .bind(user_id.as_bytes().as_slice())
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            if let Err(e) = sqlx::query("UPDATE surveys SET down = down + 1 WHERE id = ?")
                .bind(survey_id.as_bytes().as_slice())
                .execute(&state.db)
                .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            (StatusCode::OK, Json(json!({ "message": "disliked", "action": "down" })))
        }
        Some("down") => {
            if let Err(e) = sqlx::query(
                "DELETE FROM votes WHERE user_id = ? AND poll_id = ?"
            )
            .bind(user_id.as_bytes().as_slice())
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            if let Err(e) = sqlx::query(
                "UPDATE surveys SET down = GREATEST(down - 1, 0) WHERE id = ?"
            )
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            (StatusCode::OK, Json(json!({ "message": "undisliked", "action": "removed" })))
        }
        Some("up") => {
            if let Err(e) = sqlx::query(
                "UPDATE votes SET `type` = 'down' WHERE user_id = ? AND poll_id = ?"
            )
            .bind(user_id.as_bytes().as_slice())
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            if let Err(e) = sqlx::query(
                "UPDATE surveys SET down = down + 1, up = GREATEST(up - 1, 0) WHERE id = ?"
            )
            .bind(survey_id.as_bytes().as_slice())
            .execute(&state.db)
            .await
            {
                return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
            }
            (StatusCode::OK, Json(json!({ "message": "switched to down", "action": "down" })))
        }
        _ => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "message": "État inconnu" }))),
    }
}

pub async fn repub(
    State(state): State<AppState>,
    Path(survey_id): Path<Uuid>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    let user_id_str = match header_user(headers) {
        Ok(uid) => uid,
        Err(status) => return (status, Json(json!({ "message": "Non autorisé" }))),
    };
    let user_id = match Uuid::parse_str(&user_id_str) {
        Ok(uid) => uid,
        Err(_) => return (StatusCode::UNAUTHORIZED, Json(json!({ "message": "Token invalide" }))),
    };

    let already: Option<Vec<u8>> = match sqlx::query_scalar(
        "SELECT id FROM votes WHERE user_id = ? AND poll_id = ? AND `type` = 'repub'"
    )
    .bind(user_id.as_bytes().as_slice())
    .bind(survey_id.as_bytes().as_slice())
    .fetch_optional(&state.db)
    .await
    {
        Ok(v) => v,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() }))),
    };

    if already.is_some() {
        if let Err(e) = sqlx::query(
            "DELETE FROM votes WHERE user_id = ? AND poll_id = ? AND `type` = 'repub'"
        )
        .bind(user_id.as_bytes().as_slice())
        .bind(survey_id.as_bytes().as_slice())
        .execute(&state.db)
        .await
        {
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
        }
        if let Err(e) = sqlx::query(
            "UPDATE surveys SET repub = GREATEST(repub - 1, 0) WHERE id = ?"
        )
        .bind(survey_id.as_bytes().as_slice())
        .execute(&state.db)
        .await
        {
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
        }
        return (StatusCode::OK, Json(json!({ "message": "unrepub", "action": "removed" })));
    }

    let repub_id = Uuid::new_v4();
    if let Err(e) = sqlx::query(
        "INSERT INTO votes (id, user_id, poll_id, `type`) VALUES (?, ?, ?, 'repub')"
    )
    .bind(repub_id.as_bytes().as_slice())
    .bind(user_id.as_bytes().as_slice())
    .bind(survey_id.as_bytes().as_slice())
    .execute(&state.db)
    .await
    {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
    }
    if let Err(e) = sqlx::query("UPDATE surveys SET repub = repub + 1 WHERE id = ?")
        .bind(survey_id.as_bytes().as_slice())
        .execute(&state.db)
        .await
    {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "err": e.to_string() })));
    }
    (StatusCode::OK, Json(json!({ "message": "reposted", "action": "repub" })))
}
