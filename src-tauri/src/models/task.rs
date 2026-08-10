use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub note_id: String,
    pub block_ref: String,
    pub text: String,
    pub status: String,
    pub priority: Option<String>,
    pub project: Option<String>,
    pub due_at: Option<String>,
    pub scheduled_at: Option<String>,
    pub completed_at: Option<String>,
    pub position: i64,
    pub is_recurring: bool,
    pub recurrence: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTask {
    pub text: String,
    pub checked: bool,
    pub line_number: usize,
    pub due: Option<String>,
    pub scheduled: Option<String>,
    pub recurrence: Option<String>,
    pub completed_at: Option<String>,
    pub priority: Option<String>,
    pub status: Option<String>,
    pub project: Option<String>,
    pub tags: Option<Vec<String>>,
    pub assignee: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskListItem {
    pub id: String,
    pub note_id: String,
    pub note_title: String,
    pub file_path: String,
    pub text: String,
    pub status: String,
    pub priority: Option<String>,
    pub project: Option<String>,
    pub due_at: Option<String>,
    pub scheduled_at: Option<String>,
    pub recurrence: Option<String>,
    pub tags: Vec<String>,
}
