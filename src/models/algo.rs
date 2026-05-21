use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct AlgoRequest {
    pub user_id: String,
    pub limit: i32,
    pub seen_ids: Vec<String>
}

#[derive(Serialize,Deserialize, Debug)]
pub struct AlgoResponse {
    pub poll_ids: Vec<Uuid>,
    pub version: String,
}

/// Corps de requête envoyé par le front à `POST /api/survey`.
/// `seen_ids` : sondages déjà affichés, à exclure du prochain lot.
#[derive(Deserialize)]
#[serde(default)]
pub struct FeedQuery {
    pub seen_ids: Vec<String>,
    pub limit: i32,
}

impl Default for FeedQuery {
    fn default() -> Self {
        Self { seen_ids: Vec::new(), limit: 20 }
    }
}
