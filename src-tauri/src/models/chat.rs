use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chat {
    pub id: String,
    pub scope_type: Option<String>,
    pub scope_ref: Option<String>,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub chat_id: String,
    pub role: String,
    pub content: String,
    pub context_json: Option<String>,
    pub created_at: String,
}
