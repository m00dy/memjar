export interface Note {
  id: string;
  file_path: string;
  title: string;
  project: string | null;
  created_at: string;
  updated_at: string;
  archived: boolean;
  pinned: boolean;
  content_hash: string;
  word_count: number;
  task_open_count: number;
  task_done_count: number;
}

export interface NoteListItem {
  id: string;
  file_path: string;
  title: string;
  project: string | null;
  updated_at: string;
  pinned: boolean;
  tags: string[];
  task_open_count: number;
  task_done_count: number;
}

export interface TaskListItem {
  id: string;
  note_id: string;
  note_title: string;
  file_path: string;
  text: string;
  status: string;
  priority: string | null;
  project: string | null;
  due_at: string | null;
  scheduled_at: string | null;
  recurrence: string | null;
  tags: string[];
}

export interface TemplateInfo {
  file_path: string;
  title: string;
  project: string | null;
  tags: string[];
}

export interface Chat {
  id: string;
  scope_type: string | null;
  scope_ref: string | null;
  title: string;
  created_at: string;
  updated_at: string;
  model: string | null;
}

export interface ChatMessage {
  id: string;
  chat_id: string;
  role: string;
  content: string;
  context_json: string | null;
  created_at: string;
}

export interface OllamaStatus {
  available: boolean;
  models: string[];
}

export type View =
  | "inbox"
  | "today"
  | "notes"
  | "editor"
  | "projects"
  | "project-detail"
  | "tags"
  | "tag-detail"
  | "calendar"
  | "search"
  | "chat"
  | "settings";
