use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub file_path: String,
    pub title: String,
    pub project: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub archived: bool,
    pub pinned: bool,
    pub content_hash: String,
    pub word_count: i64,
    pub task_open_count: i64,
    pub task_done_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteListItem {
    pub id: String,
    pub file_path: String,
    pub title: String,
    pub project: Option<String>,
    pub updated_at: String,
    pub pinned: bool,
    pub tags: Vec<String>,
    pub task_open_count: i64,
    pub task_done_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteFrontmatter {
    pub id: Option<String>,
    pub title: Option<String>,
    pub project: Option<String>,
    pub tags: Option<Vec<String>>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub archived: Option<bool>,
    pub pinned: Option<bool>,
    pub aliases: Option<Vec<String>>,
    pub status: Option<String>,
    pub source: Option<String>,
    pub review_at: Option<String>,
    pub template: Option<bool>,
    pub due: Option<String>,
    pub priority: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedNote {
    pub frontmatter: NoteFrontmatter,
    pub content: String,
    pub tasks: Vec<super::task::ParsedTask>,
    pub links: Vec<ParsedLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedLink {
    pub raw_target: String,
    pub link_type: String, // "wiki" or "markdown"
}
