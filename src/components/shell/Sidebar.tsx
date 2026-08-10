import type { View } from "../../types";
//import icons here


interface SidebarProps {
  currentView: View;
  collapsed: boolean;
  onNavigate: (view: View) => void;
  onToggleSidebar: () => void;
  onProjectClick: (project: string) => void;
  onTagClick: (tag: string) => void;
  tags: string[];
  projects: string[];
}

const NAV_ITEMS: { view: View; label: string; icon: string }[] = [
  { view: "inbox", label: "Inbox", icon: "📥" },
  { view: "today", label: "Today", icon: "☀️" },
  { view: "notes", label: "Notes", icon: "📝" },
  { view: "calendar", label: "Calendar", icon: "📅" },
  { view: "projects", label: "Projects", icon: "📁" },
  { view: "tags", label: "Tags", icon: "🏷️" },
  { view: "search", label: "Search", icon: "🔍" },
  { view: "chat", label: "AI Chat", icon: "🤖" },
  { view: "settings", label: "Settings", icon: "⚙️" },
];

export default function Sidebar({
  currentView,
  collapsed,
  onNavigate,
  onToggleSidebar,
  onProjectClick,
  onTagClick,
  tags,
  projects,
}: SidebarProps) {
  return (
    <aside className={`sidebar${collapsed ? " collapsed" : ""}`}>
      <div className="sidebar-header">
        <img src="/logo.png" alt="Memjar" className="sidebar-logo-small" />
        {!collapsed && <span className="sidebar-logo">Memjar</span>}
        <button
          className="sidebar-collapse-btn"
          onClick={onToggleSidebar}
          title={collapsed ? "Expand sidebar" : "Collapse sidebar"}
        >
          {collapsed ? "»" : "«"}
        </button>
      </div>

      <nav className="sidebar-nav">
        {NAV_ITEMS.map((item) => (
          <button
            key={item.view}
            className={`nav-item${currentView === item.view ? " active" : ""}`}
            onClick={() => onNavigate(item.view)}
          >
            <span>{item.icon}</span>
            <span>{item.label}</span>
          </button>
        ))}
      </nav>

      {projects.length > 0 && (
        <>
          <div className="nav-section-label">Projects</div>
          <nav className="sidebar-nav">
            {projects.map((p) => (
              <button
                key={p}
                className="nav-item"
                onClick={() => onProjectClick(p)}
              >
                <span>📁</span>
                <span>{p}</span>
              </button>
            ))}
          </nav>
        </>
      )}

      {tags.length > 0 && (
        <>
          <div className="nav-section-label">Tags</div>
          <nav className="sidebar-nav">
            {tags.slice(0, 10).map((t) => (
              <button
                key={t}
                className="nav-item"
                onClick={() => onTagClick(t)}
              >
                <span>🏷️</span>
                <span>{t}</span>
              </button>
            ))}
          </nav>
        </>
      )}
    </aside>
  );
}
