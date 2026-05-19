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
