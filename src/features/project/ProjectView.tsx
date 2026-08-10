import { useNotesByProject, useTasksByProject } from "../../hooks";
import TaskList from "../../components/tasks/TaskList";
import * as api from "../../lib/api";

interface ProjectViewProps {
  project: string;
  onNoteClick: (id: string, filePath: string) => void;
  onBack: () => void;
}

export default function ProjectView({ project, onNoteClick, onBack }: ProjectViewProps) {
  const { notes, loading: notesLoading } = useNotesByProject(project);
  const { tasks, loading: tasksLoading, refresh: refreshTasks } = useTasksByProject(project);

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
          <h1>📁 {project}</h1>
        </div>
      </div>
      <div className="view-body">
        {/* Notes section */}
        <div style={{ marginBottom: "24px" }}>
          <h2 style={{ fontSize: "16px", fontWeight: 600, marginBottom: "12px", color: "var(--color-text-secondary)" }}>
            Notes ({notes.length})
          </h2>
          {notesLoading ? (
            <p className="text-muted">Loading...</p>
          ) : notes.length === 0 ? (
            <p className="text-muted">No notes in this project.</p>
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
          )}
        </div>

        {/* Tasks section */}
        <div>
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
      </div>
    </div>
  );
}
