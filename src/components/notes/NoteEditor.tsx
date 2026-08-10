import { useState, useEffect, useRef, useCallback } from "react";
import { useNoteContent } from "../../hooks";
import * as api from "../../lib/api";
import type { Note, NoteListItem } from "../../types";
import "../../styles/editor.css";

interface NoteEditorProps {
  noteId: string;
  filePath: string;
  onBack: () => void;
  onOpenNote: (id: string, filePath: string) => void;
}

type AiAction = "summarize" | "tags" | "tasks";

const AI_ACTIONS: { value: AiAction; label: string }[] = [
  { value: "summarize", label: "Summarize" },
  { value: "tags", label: "Suggest tags" },
  { value: "tasks", label: "Extract tasks" },
];

export default function NoteEditor({ noteId, filePath, onBack, onOpenNote }: NoteEditorProps) {
  const { content, setContent, loading } = useNoteContent(filePath);
  const [saving, setSaving] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [noteInfo, setNoteInfo] = useState<Note | null>(null);
  const [backlinks, setBacklinks] = useState<NoteListItem[]>([]);
  const [preview, setPreview] = useState(false);
  const [html, setHtml] = useState("");
  const [aiAction, setAiAction] = useState<AiAction>("summarize");
  const [aiResult, setAiResult] = useState<string | null>(null);
  const [aiBusy, setAiBusy] = useState(false);
  const [aiError, setAiError] = useState<string | null>(null);
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const saveTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  // Track the latest unsaved edit and the note it belongs to. Using refs that
  // are only updated when the user types avoids stale closures and saves the
  // wrong file when switching notes.
  const pendingContentRef = useRef<string>("");
  const pendingFilePathRef = useRef<string>(filePath);
  const pendingSaveRef = useRef(false);

  // Autosave with debounce
  const save = useCallback(
    async (newContent: string) => {
      setSaving(true);
      try {
        await api.saveNoteContent(filePath, newContent);
        // Re-fetch metadata (word count, task counts) and backlinks.
        api.getNote(noteId).then(setNoteInfo).catch(console.error);
        api.getBacklinks(noteId).then(setBacklinks).catch(console.error);
      } catch (err) {
        console.error("Save error:", err);
      } finally {
        setSaving(false);
      }
    },
    [filePath, noteId]
  );

  const flushPendingSave = useCallback(() => {
    if (saveTimeoutRef.current) {
      clearTimeout(saveTimeoutRef.current);
      saveTimeoutRef.current = null;
    }
    if (pendingSaveRef.current) {
      pendingSaveRef.current = false;
      const path = pendingFilePathRef.current;
      const latest = pendingContentRef.current;
      if (path && path === filePath) {
        api
          .saveNoteContent(path, latest)
          .catch((err) => console.error("Save error:", err));
      }
    }
  }, [filePath]);

  const handleChange = useCallback(
    (e: React.ChangeEvent<HTMLTextAreaElement>) => {
      const newContent = e.target.value;
      setContent(newContent);
      pendingContentRef.current = newContent;
      pendingFilePathRef.current = filePath;
      pendingSaveRef.current = true;

      // Debounced autosave (1 second)
      if (saveTimeoutRef.current) {
        clearTimeout(saveTimeoutRef.current);
      }
      saveTimeoutRef.current = setTimeout(() => {
        pendingSaveRef.current = false;
        save(newContent);
      }, 1000);
    },
    [save, setContent, filePath]
  );

  // Flush pending edits when switching to another note or closing the editor.
  useEffect(() => {
    return () => {
      flushPendingSave();
    };
  }, [flushPendingSave]);

  // Load note metadata and backlinks.
  useEffect(() => {
    api.getNote(noteId).then(setNoteInfo).catch(console.error);
    api.getBacklinks(noteId).then(setBacklinks).catch(console.error);
  }, [noteId]);

  // Render the markdown preview (debounced so we don't re-render per keystroke).
  useEffect(() => {
    if (!preview) return;
    const timeout = setTimeout(() => {
      api
        .renderMarkdown(content)
        .then(setHtml)
        .catch((err) => console.error("Preview error:", err));
    }, 250);
    return () => clearTimeout(timeout);
  }, [preview, content]);

  // Keyboard shortcut: Cmd+S / Ctrl+S
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "s") {
        e.preventDefault();
        if (saveTimeoutRef.current) {
          clearTimeout(saveTimeoutRef.current);
        }
        pendingSaveRef.current = false;
        save(content);
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [content, save]);

  const handleTogglePin = async () => {
    try {
      await api.togglePinNote(filePath);
      api.getNote(noteId).then(setNoteInfo).catch(console.error);
    } catch (err) {
      console.error("Pin error:", err);
    }
  };

  const handleToggleArchive = async () => {
    try {
      await api.toggleArchiveNote(filePath);
      onBack();
    } catch (err) {
      console.error("Archive error:", err);
    }
  };

  const handlePreviewClick = async (e: React.MouseEvent<HTMLDivElement>) => {
    const anchor = (e.target as HTMLElement).closest("a");
    if (!anchor) return;
    const href = anchor.getAttribute("href") || "";
    if (!href.startsWith("#wiki=")) return;
    e.preventDefault();
    const title = decodeURIComponent(href.slice("#wiki=".length));
    try {
      const note = await api.getNoteByTitle(title);
      if (note) {
        onOpenNote(note.id, note.file_path);
      }
    } catch (err) {
      console.error("Wikilink error:", err);
    }
  };

  const runAi = async () => {
    setAiBusy(true);
    setAiError(null);
    setAiResult(null);
    try {
      let result = "";
      if (aiAction === "summarize") {
        result = await api.aiSummarizeNote(noteId);
      } else if (aiAction === "tags") {
        result = await api.aiSuggestTags(noteId);
      } else {
        result = await api.aiExtractTasks(noteId);
      }
      setAiResult(result.trim());
    } catch (err) {
      setAiError(
        typeof err === "string" ? err : "AI action failed. Is Ollama running?"
      );
      console.error("AI error:", err);
    } finally {
      setAiBusy(false);
    }
  };

  const applySuggestedTags = async () => {
    if (!aiResult) return;
    const tags = aiResult
      .split(/[,\n]/)
      .map((t) => t.trim().replace(/^#/, "").toLowerCase())
      .filter(Boolean);
    try {
      await api.applyNoteTags(filePath, tags);
      setAiResult(null);
    } catch (err) {
      console.error("Apply tags error:", err);
    }
  };

  const insertExtractedTasks = () => {
    if (!aiResult) return;
    const addition = aiResult
      .split("\n")
      .map((l) => l.trim())
      .filter(Boolean)
      .join("\n");
    const newContent = `${content.trimEnd()}\n\n${addition}\n`;
    setContent(newContent);
    pendingContentRef.current = newContent;
    pendingSaveRef.current = false;
    if (saveTimeoutRef.current) clearTimeout(saveTimeoutRef.current);
    save(newContent);
    setAiResult(null);
  };

  if (loading) {
    return (
      <div className="editor-view">
        <div className="view-body">
          <p className="text-muted">Loading...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="editor-view">
      <div className="editor-toolbar">
        <button className="btn-secondary" onClick={onBack}>
          ← Back
        </button>
        <span className="editor-filepath">{filePath}</span>
        {noteInfo && (
          <span className="editor-stats">
            {noteInfo.word_count} words · ☑ {noteInfo.task_done_count}/
            {noteInfo.task_open_count + noteInfo.task_done_count}
          </span>
        )}
        <span className="editor-status">
          {saving ? "Saving..." : "Saved"}
        </span>
        <div style={{ marginLeft: "auto", display: "flex", gap: "6px", alignItems: "center" }}>
          <button className="btn-secondary" onClick={handleTogglePin} title="Toggle pinned">
            {noteInfo?.pinned ? "📌 Pinned" : "📌 Pin"}
          </button>
          <button className="btn-secondary" onClick={handleToggleArchive} title="Archive note">
            🗄 Archive
          </button>
          <button className="btn-secondary" onClick={() => setPreview(!preview)} title="Toggle preview">
            {preview ? "✏️ Edit" : "👁 Preview"}
          </button>
          <select
            className="ai-action-select"
            value={aiAction}
            onChange={(e) => setAiAction(e.target.value as AiAction)}
          >
            {AI_ACTIONS.map((a) => (
              <option key={a.value} value={a.value}>{a.label}</option>
            ))}
          </select>
          <button className="btn-primary" onClick={runAi} disabled={aiBusy}>
            {aiBusy ? "Thinking..." : "Run AI"}
          </button>
          {confirmDelete ? (
            <span style={{ display: "flex", gap: "6px", alignItems: "center" }}>
              <span style={{ fontSize: "13px", color: "var(--color-text-muted)" }}>Delete this note?</span>
              <button
                className="btn-danger"
                onClick={async () => {
                  try {
                    if (saveTimeoutRef.current) clearTimeout(saveTimeoutRef.current);
                    // Cancel any pending autosave so deleting the file can't
                    // be followed by a flush that recreates it.
                    pendingSaveRef.current = false;
                    await api.deleteNote(filePath);
                    onBack();
                  } catch (err) {
                    console.error("Delete error:", err);
                  }
                }}
              >
                Yes, delete
              </button>
              <button className="btn-secondary" onClick={() => setConfirmDelete(false)}>
                Cancel
              </button>
            </span>
          ) : (
            <button className="btn-secondary" onClick={() => setConfirmDelete(true)} title="Delete note">
              🗑
            </button>
          )}
        </div>
      </div>

      {preview ? (
        <div
          className="editor-preview markdown-body"
          onClick={handlePreviewClick}
          dangerouslySetInnerHTML={{ __html: html }}
        />
      ) : (
        <textarea
          ref={textareaRef}
          className="editor-textarea"
          value={content}
          onChange={handleChange}
          spellCheck
        />
      )}

      {(aiBusy || aiResult || aiError) && (
        <div className="ai-panel">
          {aiBusy && <p className="text-muted">Thinking...</p>}
          {aiError && <p className="ai-error">{aiError}</p>}
          {aiResult && (
            <>
              <pre className="ai-result">{aiResult}</pre>
              <div style={{ display: "flex", gap: "8px", marginTop: "8px" }}>
                {aiAction === "tags" && (
                  <button className="btn-primary" onClick={applySuggestedTags}>
                    Apply tags
                  </button>
                )}
                {aiAction === "tasks" && (
                  <button className="btn-primary" onClick={insertExtractedTasks}>
                    Insert into note
                  </button>
                )}
                <button className="btn-secondary" onClick={() => setAiResult(null)}>
                  Dismiss
                </button>
              </div>
            </>
          )}
        </div>
      )}

      {backlinks.length > 0 && (
        <div className="backlinks-panel">
          <div className="backlinks-title">Linked from</div>
          {backlinks.map((note) => (
            <button
              key={note.id}
              className="backlink"
              onClick={() => onOpenNote(note.id, note.file_path)}
            >
              {note.title}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
