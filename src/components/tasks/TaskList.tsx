import type { TaskListItem } from "../../types";
import "../../styles/tasks.css";

interface TaskListProps {
  tasks: TaskListItem[];
  loading: boolean;
  onTaskToggle: (taskId: string) => void;
  onNoteClick?: (noteId: string, filePath: string) => void;
}

export default function TaskList({
  tasks,
  loading,
  onTaskToggle,
  onNoteClick,
}: TaskListProps) {
  if (loading) {
    return <p className="text-muted">Loading tasks...</p>;
  }

  if (tasks.length === 0) {
    return (
      <div className="empty-state">
        <p>No tasks found.</p>
        <p className="text-muted">Tasks are extracted from your notes.</p>
      </div>
    );
  }

  return (
    <div className="task-list">
      {tasks.map((task) => (
        <div key={task.id} className="task-item">
          <button
            className="task-checkbox"
            onClick={() => onTaskToggle(task.id)}
            aria-label={`Toggle task: ${task.text}`}
          >
            {task.status === "done" ? "☑" : "☐"}
          </button>
          <div className="task-content">
            <span
              className={`task-text${task.status === "done" ? " done" : ""}`}
            >
              {task.text}
            </span>
            <div className="task-meta">
              {task.priority && (
                <span className={`priority priority-${task.priority}`}>
                  {task.priority}
                </span>
              )}
              {task.due_at && (
                <span className="task-due">Due: {task.due_at}</span>
              )}
              {task.scheduled_at && (
                <span className="task-scheduled">Scheduled: {task.scheduled_at}</span>
              )}
              {task.recurrence && (
                <span className="task-recur">↻ {task.recurrence}</span>
              )}
              {task.project && (
                <span className="badge">{task.project}</span>
              )}
              {onNoteClick ? (
                <button
                  className="task-source task-source-link"
                  onClick={() => onNoteClick(task.note_id, task.file_path)}
                  title={`Open note: ${task.note_title}`}
                >
                  {task.note_title}
                </button>
              ) : (
                <span className="task-source">{task.note_title}</span>
              )}
            </div>
          </div>
        </div>
      ))}
    </div>
  );
}
