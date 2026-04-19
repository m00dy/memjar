import { useState, useCallback } from "react";
import "./styles/globals.css";
import "./styles/layout.css";
import Sidebar from "./components/shell/Sidebar";
import NotesList from "./components/notes/NotesList";
import NoteEditor from "./components/notes/NoteEditor";
import TodayView from "./features/today/TodayView";
import InboxView from "./features/inbox/InboxView";
import SearchView from "./components/search/SearchView";
import ProjectView from "./features/project/ProjectView";
import TagView from "./features/tag/TagView";
import CalendarView from "./features/calendar/CalendarView";
import ChatPanel from "./features/chat/ChatPanel";
import SettingsView from "./features/settings/SettingsView";
import { useNotes, useTags, useProjects } from "./hooks";
import { useAppState } from "./state";
import * as api from "./lib/api";

function App() {
  const { state, navigate, openNote, openProject, openTag, openChat } =
    useAppState();
  const { notes, loading: notesLoading, refresh: refreshNotes } = useNotes();
  const tags = useTags();
  const projects = useProjects();
  const [showCreateDialog, setShowCreateDialog] = useState(false);
  const [newNoteTitle, setNewNoteTitle] = useState("");

  const handleCreateNote = useCallback(async () => {
    setShowCreateDialog(true);
  }, []);

  const handleConfirmCreate = useCallback(async () => {
    if (!newNoteTitle.trim()) return;
    try {
      const id = await api.createNote(newNoteTitle);
      setNewNoteTitle("");
      setShowCreateDialog(false);
      refreshNotes();
      // Find the note to get file_path
      const notesList = await api.listNotes();
      const created = notesList.find((n) => n.id === id);
      if (created) {
        openNote(id, created.file_path);
      }
    } catch (err) {
      console.error("Create error:", err);
    }
  }, [newNoteTitle, refreshNotes, openNote]);



  // Keyboard shortcuts
  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      // Cmd+K for search
      if ((e.metaKey || e.ctrlKey) && e.key === "k") {
        e.preventDefault();
        navigate("search");
      }
    },
    [navigate]
  );

  const renderMainContent = () => {
    switch (state.currentView) {
      case "inbox":
        return <InboxView onNoteCreated={refreshNotes} />;
      case "today":
        return <TodayView onNoteClick={openNote} />;
      case "notes":
        return (
          <NotesList
            notes={notes}
            loading={notesLoading}
            onNoteClick={openNote}
            onCreateNote={handleCreateNote}
          />
        );
      case "editor":
        if (state.selectedNoteId && state.selectedNoteFilePath) {
          return (
            <NoteEditor
              noteId={state.selectedNoteId}
              filePath={state.selectedNoteFilePath}
              onBack={() => navigate("notes")}
            />
          );
        }
        return null;
      case "search":
        return (
          <SearchView
            initialQuery={state.searchQuery}
            onNoteClick={openNote}
          />
        );
      case "calendar":
        return <CalendarView onNoteClick={openNote} />;
      case "projects":
        return (
          <div>
            <div className="view-header">
              <h1>Projects</h1>
            </div>
            <div className="view-body">
              {projects.length === 0 ? (
                <div className="empty-state">
                  <p>No projects yet.</p>
                  <p className="text-muted">Add <code>project:</code> to note frontmatter to create one.</p>
                </div>
              ) : (
                <div className="notes-list">
                  {projects.map((p) => (
                    <button
                      key={p}
                      className="note-card"
                      onClick={() => openProject(p)}
                    >
                      <span className="note-title">📁 {p}</span>
                    </button>
                  ))}
                </div>
              )}
            </div>
          </div>
        );
      case "project-detail":
        if (state.selectedProject) {
          return (
            <ProjectView
              project={state.selectedProject}
              onNoteClick={openNote}
              onBack={() => navigate("projects")}
            />
          );
        }
        return null;
      case "tags":
        return (
          <div>
            <div className="view-header">
              <h1>Tags</h1>
            </div>
            <div className="view-body">
              {tags.length === 0 ? (
                <div className="empty-state">
                  <p>No tags yet.</p>
                  <p className="text-muted">Add <code>tags:</code> to note frontmatter to create them.</p>
                </div>
              ) : (
                <div style={{ display: "flex", flexWrap: "wrap", gap: "8px" }}>
                  {tags.map((t) => (
                    <button
                      key={t}
                      className="tag"
                      style={{ fontSize: "14px", padding: "6px 14px", cursor: "pointer", border: "none" }}
                      onClick={() => openTag(t)}
                    >
                      {t}
                    </button>
                  ))}
                </div>
              )}
            </div>
          </div>
        );
      case "tag-detail":
        if (state.selectedTag) {
          return (
            <TagView
              tag={state.selectedTag}
              onNoteClick={openNote}
              onBack={() => navigate("tags")}
            />
          );
        }
        return null;
      case "chat":
        return (
          <ChatPanel
            chatId={state.selectedChatId}
            onChatSelect={openChat}
            contextNoteId={state.selectedNoteId}
          />
        );
      case "settings":
        return <SettingsView />;
      default:
        return null;
    }
  };

  return (
    <div className="app-layout" onKeyDown={handleKeyDown} tabIndex={-1}>
      <Sidebar
        currentView={state.currentView}
        collapsed={state.sidebarCollapsed}
        onNavigate={navigate}
        tags={tags}
        projects={projects}
        onProjectClick={openProject}
        onTagClick={openTag}
      />
      <main className="main-content">{renderMainContent()}</main>

      {/* Create note dialog */}
      {showCreateDialog && (
        <div
          style={{
            position: "fixed",
            inset: 0,
            background: "rgba(0,0,0,0.3)",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            zIndex: 1000,
          }}
          onClick={() => setShowCreateDialog(false)}
        >
          <div
            style={{
              background: "white",
              padding: "24px",
              borderRadius: "12px",
              width: "400px",
              boxShadow: "var(--shadow-card)",
            }}
            onClick={(e) => e.stopPropagation()}
          >
            <h2 style={{ marginBottom: "16px", fontSize: "18px" }}>
              New Note
            </h2>
            <input
              type="text"
              placeholder="Note title..."
              value={newNoteTitle}
              onChange={(e) => setNewNoteTitle(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") handleConfirmCreate();
                if (e.key === "Escape") setShowCreateDialog(false);
              }}
              autoFocus
              style={{ width: "100%", marginBottom: "16px" }}
            />
            <div style={{ display: "flex", gap: "8px", justifyContent: "flex-end" }}>
              <button
                className="btn-secondary"
                onClick={() => setShowCreateDialog(false)}
              >
                Cancel
              </button>
              <button className="btn-primary" onClick={handleConfirmCreate}>
                Create
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
