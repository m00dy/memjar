import { useState, useMemo, useCallback } from "react";
import { useTasksInRange } from "../../hooks";
import * as api from "../../lib/api";
import "../../styles/calendar.css";
import type { TaskListItem } from "../../types";

interface CalendarViewProps {
  onNoteClick?: (id: string, filePath: string) => void;
}

function formatDate(year: number, month: number, day: number): string {
  return `${year}-${String(month + 1).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

function getDaysInMonth(year: number, month: number): number {
  return new Date(year, month + 1, 0).getDate();
}

function getFirstDayOfWeek(year: number, month: number): number {
  return new Date(year, month, 1).getDay();
}

const MONTH_NAMES = [
  "January", "February", "March", "April", "May", "June",
  "July", "August", "September", "October", "November", "December",
];

const DAY_NAMES = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

export default function CalendarView({ onNoteClick }: CalendarViewProps) {
  const today = new Date();
  const [currentYear, setCurrentYear] = useState(today.getFullYear());
  const [currentMonth, setCurrentMonth] = useState(today.getMonth());
  const [draggedTask, setDraggedTask] = useState<TaskListItem | null>(null);

  // Calculate date range for the visible calendar
  const { startDate, endDate } = useMemo(() => {
    const start = formatDate(currentYear, currentMonth, 1);
    const daysInMonth = getDaysInMonth(currentYear, currentMonth);
    const end = formatDate(currentYear, currentMonth, daysInMonth);
    return { startDate: start, endDate: end };
  }, [currentYear, currentMonth]);

  const { tasks, refresh } = useTasksInRange(startDate, endDate);

  const tasksByDate = useMemo(() => {
    const map: Record<string, TaskListItem[]> = {};
    for (const task of tasks) {
      if (task.due_at) {
        const dateKey = task.due_at.slice(0, 10);
        if (!map[dateKey]) map[dateKey] = [];
        map[dateKey].push(task);
      }
    }
    return map;
  }, [tasks]);

  const daysInMonth = getDaysInMonth(currentYear, currentMonth);
  const firstDay = getFirstDayOfWeek(currentYear, currentMonth);
  const todayStr = formatDate(today.getFullYear(), today.getMonth(), today.getDate());

  const goToPrev = () => {
    if (currentMonth === 0) {
      setCurrentYear(currentYear - 1);
      setCurrentMonth(11);
    } else {
      setCurrentMonth(currentMonth - 1);
    }
  };

  const goToNext = () => {
    if (currentMonth === 11) {
      setCurrentYear(currentYear + 1);
      setCurrentMonth(0);
    } else {
      setCurrentMonth(currentMonth + 1);
    }
  };

  const goToToday = () => {
    const now = new Date();
    setCurrentYear(now.getFullYear());
    setCurrentMonth(now.getMonth());
  };

  const handleDragStart = useCallback((e: React.DragEvent, task: TaskListItem) => {
    e.dataTransfer.setData("text/plain", task.id);
    e.dataTransfer.setData("application/memjar-task", task.id);
    e.dataTransfer.effectAllowed = "move";
    document.body.classList.add("is-dragging-task");
    setDraggedTask(task);
  }, []);

  const handleDragEnd = useCallback(() => {
    document.body.classList.remove("is-dragging-task");
    setDraggedTask(null);
  }, []);

  const handleDragEnter = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
  }, []);

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
  }, []);

  const handleDrop = useCallback(
    async (e: React.DragEvent, dateStr: string) => {
      e.preventDefault();
      e.stopPropagation();
      const taskId = e.dataTransfer.getData("application/memjar-task") || e.dataTransfer.getData("text/plain");
      
      document.body.classList.remove("is-dragging-task");
      setDraggedTask(null);

      if (!taskId) return;

      try {
        await api.updateTaskDue(taskId, dateStr);
        refresh();
      } catch (err) {
        console.error("Failed to reschedule task:", err);
      }
    },
    [refresh]
  );

  const handleToggle = async (taskId: string) => {
    try {
      await api.toggleTask(taskId);
      refresh();
    } catch (err) {
      console.error("Toggle error:", err);
    }
  };

  const handleDayClick = useCallback(async (dateStr: string) => {
    try {
      const title = dateStr;
      const id = await api.createNote(title);
      const notesList = await api.listNotes();
      const created = notesList.find((n) => n.id === id);
      if (created && onNoteClick) {
        onNoteClick(id, created.file_path);
      }
    } catch (err) {
      console.error("Failed to create date note:", err);
    }
  }, [onNoteClick]);

  // Build calendar grid
  const cells: React.ReactNode[] = [];

  // Empty cells for days before month starts
  for (let i = 0; i < firstDay; i++) {
    cells.push(<div key={`empty-${i}`} className="calendar-cell calendar-cell-empty" />);
  }

  // Day cells
  for (let day = 1; day <= daysInMonth; day++) {
    const dateStr = formatDate(currentYear, currentMonth, day);
    const dayTasks = tasksByDate[dateStr] || [];
    const isToday = dateStr === todayStr;

    cells.push(
      <div
        key={dateStr}
        className={`calendar-cell${isToday ? " calendar-cell-today" : ""}${draggedTask ? " calendar-cell-droppable" : ""}`}
        onDragEnter={handleDragEnter}
        onDragOver={handleDragOver}
        onDrop={(e) => handleDrop(e, dateStr)}
        onClick={() => { if (dayTasks.length === 0) handleDayClick(dateStr); }}
      >
        <div className="calendar-day-number">{day}</div>
        <div className="calendar-tasks">
          {dayTasks.map((task) => (
            <div
              key={task.id}
              className={`calendar-task${task.status === "done" ? " calendar-task-done" : ""}${task.priority ? ` calendar-task-${task.priority}` : ""}`}
              draggable={true}
              onDragStart={(e) => {
                e.stopPropagation();
                handleDragStart(e, task);
              }}
              onDragEnd={handleDragEnd}
              onClick={(e) => e.stopPropagation()}
            >
              <button
                className="calendar-task-check"
                onClick={() => handleToggle(task.id)}
              >
                {task.status === "done" ? "☑" : "☐"}
              </button>
              <span className="calendar-task-text" title={task.text}>
                {task.text}
              </span>
            </div>
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="calendar-view">
      <div className="view-header">
        <div className="calendar-header">
          <h1>Calendar</h1>
          <div className="calendar-nav">
            <button className="btn-secondary" onClick={goToPrev}>←</button>
            <button className="btn-secondary" onClick={goToToday}>Today</button>
            <span className="calendar-month-label">
              {MONTH_NAMES[currentMonth]} {currentYear}
            </span>
            <button className="btn-secondary" onClick={goToNext}>→</button>
          </div>
        </div>
      </div>
      <div className="view-body calendar-body">
        <div className="calendar-grid">
          {/* Day headers */}
          {DAY_NAMES.map((d) => (
            <div key={d} className="calendar-day-header">{d}</div>
          ))}
          {cells}
        </div>
      </div>
    </div>
  );
}
