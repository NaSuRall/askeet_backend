use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct AlgoRequest {
    user_id: Uuid,
    limit: i32,
    seen_ids: Vec<String>
}

#[derive(Serialize,Deserialize, Debug)]
pub struct AlgoResponse {
    poll_ids: Vec<Uuid>,
    version: String,
}
