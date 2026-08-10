import { useNotesByTag, useTasksByTag } from "../../hooks";
import TaskList from "../../components/tasks/TaskList";
import * as api from "../../lib/api";

interface TagViewProps {
  tag: string;
  onNoteClick: (id: string, filePath: string) => void;
  onBack: () => void;
}

export default function TagView({ tag, onNoteClick, onBack }: TagViewProps) {
  const { notes, loading } = useNotesByTag(tag);
  const { tasks, loading: tasksLoading, refresh: refreshTasks } = useTasksByTag(tag);

  const handleToggle = async (taskId: string) => {
    try {
      await api.toggleTask(taskId);
      refreshTasks();
    } catch (err) {
      console.error("Toggle error:", err);
    }
  };

  return (
    <div>
      <div className="view-header">
        <div style={{ display: "flex", alignItems: "center", gap: "12px" }}>
          <button className="btn-secondary" onClick={onBack}>← Back</button>
          <h1>🏷️ {tag}</h1>
        </div>
      </div>
      <div className="view-body">
        {loading ? (
          <p className="text-muted">Loading...</p>
        ) : notes.length === 0 ? (
          <p className="text-muted">No notes with this tag.</p>
        ) : (
          <>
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
                          <span key={t} className="tag">{t}</span>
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

            <div style={{ marginTop: "24px" }}>
              <h2 style={{ fontSize: "16px", fontWeight: 600, marginBottom: "12px", color: "var(--color-text-secondary)" }}>
                Tasks ({tasks.length})
              </h2>
              <TaskList
                tasks={tasks}
                loading={tasksLoading}
                onTaskToggle={handleToggle}
                onNoteClick={onNoteClick}
              />
            </div>
          </>
        )}
      </div>
    </div>
  );
}
