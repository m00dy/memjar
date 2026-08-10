import { useTasksToday } from "../../hooks";
import { useTasksCompletedToday } from "../../hooks";
import TaskList from "../../components/tasks/TaskList";
import * as api from "../../lib/api";

interface TodayViewProps {
  onNoteClick?: (id: string, filePath: string) => void;
}

export default function TodayView({ onNoteClick }: TodayViewProps) {
  const { tasks, loading, refresh } = useTasksToday();
  const { tasks: completedTasks, refresh: refreshCompleted } = useTasksCompletedToday();

  const handleToggle = async (taskId: string) => {
    try {
      await api.toggleTask(taskId);
      refresh();
      refreshCompleted();
    } catch (err) {
      console.error("Toggle error:", err);
    }
  };

  return (
    <div>
      <div className="view-header">
        <h1>Today</h1>
      </div>
      <div className="view-body">
        <TaskList
          tasks={tasks}
          loading={loading}
          onTaskToggle={handleToggle}
          onNoteClick={onNoteClick}
        />
        {!loading && tasks.length === 0 && (
          <div className="empty-state">
            <p>Nothing due today.</p>
            <p className="text-muted">
              Add due dates to tasks in your notes to see them here.
            </p>
          </div>
        )}

        <div style={{ marginTop: "24px" }}>
          <h2 style={{ fontSize: "16px", fontWeight: 600, marginBottom: "12px", color: "var(--color-text-secondary)" }}>
            Completed today ({completedTasks.length})
          </h2>
          {completedTasks.length > 0 ? (
            <TaskList
              tasks={completedTasks}
              loading={false}
              onTaskToggle={handleToggle}
              onNoteClick={onNoteClick}
            />
          ) : (
            <p className="text-muted">Nothing completed yet today.</p>
          )}
        </div>
      </div>
    </div>
  );
}
