import type { NoteListItem } from "../../types";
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
          <button className="btn-primary" onClick={onCreateNote}>
            + New Note
          </button>
        </div>
      </div>
      <div className="view-body">
        {loading ? (
          <p className="text-muted">Loading...</p>
        ) : notes.length === 0 ? (
          <div className="empty-state">
            <p>No notes yet.</p>
            <p className="text-muted">
              Create your first note to get started.
            </p>
          </div>
        ) : (
          <div className="notes-list">
            {notes.map((note) => (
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
