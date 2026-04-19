import { useState, useEffect, useRef, useCallback } from "react";
import { useNoteContent } from "../../hooks";
import * as api from "../../lib/api";
import "../../styles/editor.css";

interface NoteEditorProps {
  noteId: string;
  filePath: string;
  onBack: () => void;
}

export default function NoteEditor({ filePath, onBack }: NoteEditorProps) {
  const { content, setContent, loading } = useNoteContent(filePath);
  const [saving, setSaving] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const saveTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  // Autosave with debounce
  const save = useCallback(
    async (newContent: string) => {
      setSaving(true);
      try {
        await api.saveNoteContent(filePath, newContent);
      } catch (err) {
        console.error("Save error:", err);
      } finally {
        setSaving(false);
      }
    },
    [filePath]
  );

  const handleChange = useCallback(
    (e: React.ChangeEvent<HTMLTextAreaElement>) => {
      const newContent = e.target.value;
      setContent(newContent);

      // Debounced autosave (1 second)
      if (saveTimeoutRef.current) {
        clearTimeout(saveTimeoutRef.current);
      }
      saveTimeoutRef.current = setTimeout(() => {
        save(newContent);
      }, 1000);
    },
    [save, setContent]
  );

  // Save on unmount if pending
  useEffect(() => {
    return () => {
      if (saveTimeoutRef.current) {
        clearTimeout(saveTimeoutRef.current);
      }
    };
  }, []);

  // Keyboard shortcut: Cmd+S / Ctrl+S
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "s") {
        e.preventDefault();
        if (saveTimeoutRef.current) {
          clearTimeout(saveTimeoutRef.current);
        }
        save(content);
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [content, save]);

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
        <span className="editor-status">
          {saving ? "Saving..." : "Saved"}
        </span>
        <div style={{ marginLeft: "auto" }}>
          {confirmDelete ? (
            <span style={{ display: "flex", gap: "6px", alignItems: "center" }}>
              <span style={{ fontSize: "13px", color: "var(--color-text-muted)" }}>Delete this note?</span>
              <button
                className="btn-danger"
                onClick={async () => {
                  try {
                    if (saveTimeoutRef.current) clearTimeout(saveTimeoutRef.current);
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
              🗑 Delete
            </button>
          )}
        </div>
      </div>
      <textarea
        ref={textareaRef}
        className="editor-textarea"
        value={content}
        onChange={handleChange}
        spellCheck
      />
    </div>
  );
}
