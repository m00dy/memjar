import { useTasksToday } from "../../hooks";
import TaskList from "../../components/tasks/TaskList";
import * as api from "../../lib/api";

interface TodayViewProps {
  onNoteClick?: (id: string, filePath: string) => void;
}

export default function TodayView(_props: TodayViewProps) {
  const { tasks, loading, refresh } = useTasksToday();

  const handleToggle = async (taskId: string) => {
    try {
      await api.toggleTask(taskId);
      refresh();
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
          onNoteClick={() => {}}
        />
        {!loading && tasks.length === 0 && (
          <div className="empty-state">
            <p>Nothing due today.</p>
            <p className="text-muted">
              Add due dates to tasks in your notes to see them here.
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
