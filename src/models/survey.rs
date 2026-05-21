use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::prelude::*;

#[derive(Serialize,sqlx::FromRow)]
pub struct Survey {
    pub id: Uuid,
    pub creator_id: Uuid,
    pub title: String,
    pub img: Option<String>,
    pub up: Option<i32>,
    pub color: Option<String>,
    pub category_id: Option<Uuid>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub down: Option<i32>
}
#[derive(Serialize,Deserialize,Debug, sqlx::FromRow)]
pub struct SurveyOption {
    pub id: Option<Uuid>,
    pub creator_id: Option<Uuid>,
    pub title: Option<String>,
    pub img: Option<String>,
    pub up: Option<i32>,
    pub color: Option<Uuid>,
    pub category_id: Option<Uuid>
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct CreateSurvey {
    pub creator_id: Uuid,
    pub title: String,
    pub img: Option<String>,
    pub category_id: Option<Uuid>
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct SurveyAnswerUser {
    pub survey_answer_id: Uuid
}
