import type { NoteListItem } from "../../types";
import { useEffect, useState } from "react";
import * as api from "../../lib/api";
import "../../styles/notes.css";

interface NotesListProps {
  notes: NoteListItem[];
  loading: boolean;
  onNoteClick: (id: string, filePath: string) => void;
  onCreateNote: () => void;
}

export default function NotesList({
  notes,
  loading,
  onNoteClick,
  onCreateNote,
}: NotesListProps) {
  const [showArchived, setShowArchived] = useState(false);
  const [archivedNotes, setArchivedNotes] = useState<NoteListItem[]>([]);

  useEffect(() => {
    if (!showArchived) return;
    api.listArchivedNotes().then(setArchivedNotes).catch(console.error);
  }, [showArchived]);

  const visibleNotes = showArchived ? archivedNotes : notes;

  return (
    <div className="notes-view">
      <div className="view-header">
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
          }}
        >
          <h1>Notes</h1>
          <div style={{ display: "flex", gap: "8px", alignItems: "center" }}>
            <label style={{ fontSize: "13px", color: "var(--color-text-secondary)" }}>
              <input
                type="checkbox"
                checked={showArchived}
                onChange={(e) => setShowArchived(e.target.checked)}
                style={{ marginRight: "4px" }}
              />
              Archived
            </label>
            <button className="btn-primary" onClick={onCreateNote}>
              + New Note
            </button>
          </div>
        </div>
      </div>
      <div className="view-body">
        {loading ? (
          <p className="text-muted">Loading...</p>
        ) : visibleNotes.length === 0 ? (
          <div className="empty-state">
            <p>{showArchived ? "No archived notes." : "No notes yet."}</p>
            <p className="text-muted">
              {showArchived
                ? "Archive a note from its editor to see it here."
                : "Create your first note to get started."}
            </p>
          </div>
        ) : (
          <div className="notes-list">
            {visibleNotes.map((note) => (
              <button
                key={note.id}
                className="note-card"
                onClick={() => onNoteClick(note.id, note.file_path)}
              >
                <div className="note-card-header">
                  <span className="note-title">
                    {note.pinned && "📌 "}
                    {note.title}
                  </span>
                  {note.project && (
                    <span className="badge">{note.project}</span>
                  )}
                </div>
                <div className="note-card-meta">
                  {note.tags.length > 0 && (
                    <span className="note-tags">
                      {note.tags.map((t) => (
                        <span key={t} className="tag">
                          {t}
                        </span>
                      ))}
                    </span>
                  )}
                  {(note.task_open_count > 0 || note.task_done_count > 0) && (
                    <span className="task-count">
                      ✓ {note.task_done_count}/{note.task_open_count + note.task_done_count}
                    </span>
                  )}
                  <span className="note-date">
                    {new Date(note.updated_at).toLocaleDateString()}
                  </span>
                </div>
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
