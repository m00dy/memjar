import { useState, useEffect, useCallback } from "react";
import { listen } from "@tauri-apps/api/event";
import type { NoteListItem, TaskListItem, Chat, ChatMessage, OllamaStatus } from "../types";
import * as api from "../lib/api";

/** Fetch notes list with auto-refresh on index-updated events */
export function useNotes() {
  const [notes, setNotes] = useState<NoteListItem[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    try {
      const result = await api.listNotes();
      setNotes(result);
    } catch (err) {
      console.error("Failed to fetch notes:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => {
      refresh();
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [refresh]);

  return { notes, loading, refresh };
}

/** Fetch tasks for the Today view */
export function useTasksToday() {
  const [tasks, setTasks] = useState<TaskListItem[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    try {
      const result = await api.listTasksToday();
      setTasks(result);
    } catch (err) {
      console.error("Failed to fetch today tasks:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => {
      refresh();
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [refresh]);

  return { tasks, loading, refresh };
}

/** Fetch all open tasks */
export function useTasksAll() {
  const [tasks, setTasks] = useState<TaskListItem[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    try {
      const result = await api.listTasksAll();
      setTasks(result);
    } catch (err) {
      console.error("Failed to fetch all tasks:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => {
      refresh();
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [refresh]);

  return { tasks, loading, refresh };
}

/** Search notes */
export function useSearch(query: string) {
  const [results, setResults] = useState<NoteListItem[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!query.trim()) {
      setResults([]);
      return;
    }

    setLoading(true);
    const timeout = setTimeout(async () => {
      try {
        const result = await api.searchNotes(query);
        setResults(result);
      } catch (err) {
        console.error("Search error:", err);
      } finally {
        setLoading(false);
      }
    }, 200); // debounce

    return () => clearTimeout(timeout);
  }, [query]);

  return { results, loading };
}

/** Fetch note content for the editor */
export function useNoteContent(filePath: string | null) {
  const [content, setContent] = useState<string>("");
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!filePath) {
      setContent("");
      return;
    }

    setLoading(true);
    api
      .readNoteContent(filePath)
      .then((c) => setContent(c))
      .catch((err) => console.error("Failed to read note:", err))
      .finally(() => setLoading(false));
  }, [filePath]);

  return { content, setContent, loading };
}

/** Fetch tags */
export function useTags() {
  const [tags, setTags] = useState<string[]>([]);

  useEffect(() => {
    api.listTags().then(setTags).catch(console.error);
    const unlisten = listen("index-updated", () => {
      api.listTags().then(setTags).catch(console.error);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  return tags;
}

/** Fetch projects */
export function useProjects() {
  const [projects, setProjects] = useState<string[]>([]);

  useEffect(() => {
    api.listProjects().then(setProjects).catch(console.error);
    const unlisten = listen("index-updated", () => {
      api.listProjects().then(setProjects).catch(console.error);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  return projects;
}

/** Fetch notes by project */
export function useNotesByProject(project: string | null) {
  const [notes, setNotes] = useState<NoteListItem[]>([]);
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    if (!project) { setNotes([]); return; }
    setLoading(true);
    try {
      const result = await api.listNotesByProject(project);
      setNotes(result);
    } catch (err) {
      console.error("Failed to fetch project notes:", err);
    } finally {
      setLoading(false);
    }
  }, [project]);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => { refresh(); });
    return () => { unlisten.then((fn) => fn()); };
  }, [refresh]);

  return { notes, loading, refresh };
}

/** Fetch tasks by project */
export function useTasksByProject(project: string | null) {
  const [tasks, setTasks] = useState<TaskListItem[]>([]);
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    if (!project) { setTasks([]); return; }
    setLoading(true);
    try {
      const result = await api.listTasksByProject(project);
      setTasks(result);
    } catch (err) {
      console.error("Failed to fetch project tasks:", err);
    } finally {
      setLoading(false);
    }
  }, [project]);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => { refresh(); });
    return () => { unlisten.then((fn) => fn()); };
  }, [refresh]);

  return { tasks, loading, refresh };
}

/** Fetch tasks by tag */
export function useTasksByTag(tag: string | null) {
  const [tasks, setTasks] = useState<TaskListItem[]>([]);
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    if (!tag) { setTasks([]); return; }
    setLoading(true);
    try {
      const result = await api.listTasksByTag(tag);
      setTasks(result);
    } catch (err) {
      console.error("Failed to fetch tag tasks:", err);
    } finally {
      setLoading(false);
    }
  }, [tag]);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => { refresh(); });
    return () => { unlisten.then((fn) => fn()); };
  }, [refresh]);

  return { tasks, loading, refresh };
}

/** Fetch tasks completed today */
export function useTasksCompletedToday() {
  const [tasks, setTasks] = useState<TaskListItem[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    try {
      const result = await api.listTasksCompletedToday();
      setTasks(result);
    } catch (err) {
      console.error("Failed to fetch completed tasks:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => { refresh(); });
    return () => { unlisten.then((fn) => fn()); };
  }, [refresh]);

  return { tasks, loading, refresh };
}

/** Fetch notes by tag */
export function useNotesByTag(tag: string | null) {
  const [notes, setNotes] = useState<NoteListItem[]>([]);
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    if (!tag) { setNotes([]); return; }
    setLoading(true);
    try {
      const result = await api.listNotesByTag(tag);
      setNotes(result);
    } catch (err) {
      console.error("Failed to fetch tag notes:", err);
    } finally {
      setLoading(false);
    }
  }, [tag]);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => { refresh(); });
    return () => { unlisten.then((fn) => fn()); };
  }, [refresh]);

  return { notes, loading, refresh };
}

/** Fetch tasks in a date range (for calendar) */
export function useTasksInRange(startDate: string, endDate: string) {
  const [tasks, setTasks] = useState<TaskListItem[]>([]);
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    if (!startDate || !endDate) return;
    setLoading(true);
    try {
      const result = await api.listTasksInRange(startDate, endDate);
      setTasks(result);
    } catch (err) {
      console.error("Failed to fetch calendar tasks:", err);
    } finally {
      setLoading(false);
    }
  }, [startDate, endDate]);

  useEffect(() => {
    refresh();
    const unlisten = listen("index-updated", () => { refresh(); });
    return () => { unlisten.then((fn) => fn()); };
  }, [refresh]);

  return { tasks, loading, refresh };
}

/** Ollama status */
export function useOllamaStatus() {
  const [status, setStatus] = useState<OllamaStatus>({ available: false, models: [] });
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const result = await api.checkOllamaStatus();
      setStatus(result);
    } catch (err) {
      console.error("Ollama status check failed:", err);
      setStatus({ available: false, models: [] });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { refresh(); }, [refresh]);

  return { status, loading, refresh };
}

/** Chat list */
export function useChats() {
  const [chats, setChats] = useState<Chat[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    try {
      const result = await api.listChats();
      setChats(result);
    } catch (err) {
      console.error("Failed to fetch chats:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { refresh(); }, [refresh]);

  return { chats, loading, refresh };
}

/** Chat messages */
export function useChatMessages(chatId: string | null) {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    if (!chatId) { setMessages([]); return; }
    setLoading(true);
    try {
      const result = await api.getChatMessages(chatId);
      setMessages(result);
    } catch (err) {
      console.error("Failed to fetch messages:", err);
    } finally {
      setLoading(false);
    }
  }, [chatId]);

  useEffect(() => {
    refresh();
    const unlisten = listen("chat-response", () => { refresh(); });
    return () => { unlisten.then((fn) => fn()); };
  }, [refresh]);

  return { messages, loading, refresh };
}
