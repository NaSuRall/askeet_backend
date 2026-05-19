use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize,Deserialize, sqlx::FromRow)]
pub struct Answer {
    pub id: Uuid,
    pub text: String,
    pub img: Option<String>
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct AnswerOption {
    pub id: Option<Uuid>,
    pub text: Option<String>,
    pub img: Option<String>
}
