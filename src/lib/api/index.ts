// Copilot: always use Tauri invoke for backend calls, never fetch local system APIs
import { invoke } from "@tauri-apps/api/core";
import type { Note, NoteListItem, TaskListItem, Chat, ChatMessage, OllamaStatus } from "../../types";

// ── Notes ──

export async function listNotes(): Promise<NoteListItem[]> {
  return invoke<NoteListItem[]>("list_notes");
}

export async function getNote(id: string): Promise<Note | null> {
  return invoke<Note | null>("get_note", { id });
}

export async function readNoteContent(filePath: string): Promise<string> {
  return invoke<string>("read_note_content", { filePath });
}

export async function saveNoteContent(
  filePath: string,
  content: string
): Promise<void> {
  return invoke("save_note_content", { filePath, content });
}

export async function createNote(
  title: string,
  project?: string,
  tags?: string[]
): Promise<string> {
  return invoke<string>("create_note", { title, project, tags });
}

export async function deleteNote(filePath: string): Promise<void> {
  return invoke("delete_note", { filePath });
}

export async function getBacklinks(noteId: string): Promise<NoteListItem[]> {
  return invoke<NoteListItem[]>("get_backlinks", { noteId });
}

export async function listTags(): Promise<string[]> {
  return invoke<string[]>("list_tags");
}

export async function listProjects(): Promise<string[]> {
  return invoke<string[]>("list_projects");
}

export async function listNotesByProject(project: string): Promise<NoteListItem[]> {
  return invoke<NoteListItem[]>("list_notes_by_project", { project });
}

export async function listNotesByTag(tag: string): Promise<NoteListItem[]> {
  return invoke<NoteListItem[]>("list_notes_by_tag", { tag });
}

// ── Tasks ──

export async function listTasksToday(): Promise<TaskListItem[]> {
  return invoke<TaskListItem[]>("list_tasks_today");
}

export async function listTasksAll(): Promise<TaskListItem[]> {
  return invoke<TaskListItem[]>("list_tasks_all");
}

export async function toggleTask(taskId: string): Promise<void> {
  return invoke("toggle_task", { taskId });
}

export async function listTasksByProject(project: string): Promise<TaskListItem[]> {
  return invoke<TaskListItem[]>("list_tasks_by_project", { project });
}

export async function listTasksInRange(startDate: string, endDate: string): Promise<TaskListItem[]> {
  return invoke<TaskListItem[]>("list_tasks_in_range", { startDate, endDate });
}

export async function updateTaskDue(taskId: string, newDue: string): Promise<void> {
  return invoke("update_task_due", { taskId, newDue });
}

// ── Search ──

export async function searchNotes(query: string): Promise<NoteListItem[]> {
  return invoke<NoteListItem[]>("search_notes", { query });
}

// ── Workspace ──

export async function getWorkspacePath(): Promise<string> {
  return invoke<string>("get_workspace_path");
}

// ── Chat / AI ──

export async function checkOllamaStatus(): Promise<OllamaStatus> {
  return invoke<OllamaStatus>("check_ollama_status");
}

export async function listOllamaModels(): Promise<string[]> {
  return invoke<string[]>("list_ollama_models");
}

export async function listChats(): Promise<Chat[]> {
  return invoke<Chat[]>("list_chats");
}

export async function getChatMessages(chatId: string): Promise<ChatMessage[]> {
  return invoke<ChatMessage[]>("get_chat_messages", { chatId });
}

export async function deleteChat(chatId: string): Promise<void> {
  return invoke("delete_chat", { chatId });
}

export async function chatSendMessage(
  message: string,
  chatId?: string,
  contextNoteId?: string,
  model?: string
): Promise<ChatMessage> {
  return invoke<ChatMessage>("chat_send_message", {
    chatId,
    message,
    contextNoteId,
    model,
  });
}
