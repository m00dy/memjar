import { useState, useEffect } from "react";
import { useOllamaStatus } from "../../hooks";
import * as api from "../../lib/api";
import "../../styles/settings.css";

export default function SettingsView() {
  const { status: ollamaStatus, loading: ollamaLoading, refresh: refreshOllama } = useOllamaStatus();
  const [workspacePath, setWorkspacePath] = useState("");
  const [newWorkspacePath, setNewWorkspacePath] = useState("");
  const [switching, setSwitching] = useState(false);
  const [switchError, setSwitchError] = useState<string | null>(null);

  useEffect(() => {
    api.getWorkspacePath().then((p) => {
      setWorkspacePath(p);
      setNewWorkspacePath(p);
    }).catch(console.error);
  }, []);

  const handleSwitchWorkspace = async () => {
    if (!newWorkspacePath.trim() || switching) return;
    setSwitching(true);
    setSwitchError(null);
    try {
      await api.setWorkspacePath(newWorkspacePath.trim());
      // The backend relaunches the app; nothing runs after this line.
    } catch (err) {
      setSwitchError(
        typeof err === "string" ? err : "Failed to switch workspace."
      );
      console.error("Workspace switch error:", err);
      setSwitching(false);
    }
  };

  return (
    <div>
      <div className="view-header">
        <h1>Settings</h1>
      </div>
      <div className="view-body settings-body">
        {/* Workspace */}
        <section className="settings-section">
          <h2 className="settings-section-title">Workspace</h2>
          <div className="settings-row">
            <label className="settings-label">Current workspace</label>
            <span className="settings-value">{workspacePath}</span>
          </div>
          <div className="settings-row">
            <label className="settings-label">Switch workspace</label>
            <div className="settings-value" style={{ display: "flex", gap: "8px", alignItems: "center" }}>
              <input
                type="text"
                style={{ flex: 1, minWidth: 0 }}
                value={newWorkspacePath}
                onChange={(e) => setNewWorkspacePath(e.target.value)}
                placeholder="/absolute/path/to/workspace"
              />
              <button className="btn-primary" onClick={handleSwitchWorkspace} disabled={switching}>
                {switching ? "Switching..." : "Switch"}
              </button>
            </div>
            <p className="text-muted" style={{ marginTop: "6px", fontSize: "12px" }}>
              The app will restart with the new workspace. Existing notes stay where they are.
            </p>
            {switchError && (
              <p className="settings-error">{switchError}</p>
            )}
          </div>
        </section>

        {/* AI / Ollama */}
        <section className="settings-section">
          <h2 className="settings-section-title">AI (Ollama)</h2>
          <div className="settings-row">
            <label className="settings-label">Status</label>
            <div className="settings-value">
              {ollamaLoading ? (
                <span className="text-muted">Checking...</span>
              ) : ollamaStatus.available ? (
                <span style={{ color: "var(--color-success)" }}>● Connected</span>
              ) : (
                <span style={{ color: "var(--color-danger)" }}>● Not available</span>
              )}
              <button
                className="btn-secondary"
                onClick={refreshOllama}
                style={{ marginLeft: "12px", fontSize: "12px", padding: "2px 8px" }}
              >
                Refresh
              </button>
            </div>
          </div>

          {ollamaStatus.available && ollamaStatus.models.length > 0 && (
            <div className="settings-row">
              <label className="settings-label">Installed models</label>
              <div className="settings-value">
                <div style={{ display: "flex", flexWrap: "wrap", gap: "6px" }}>
                  {ollamaStatus.models.map((m) => (
                    <span key={m} className="badge">{m}</span>
                  ))}
                </div>
              </div>
            </div>
          )}

          {!ollamaStatus.available && (
            <div className="settings-help">
              <p>To enable AI features:</p>
              <ol>
                <li>Install Ollama from <a href="https://ollama.com" target="_blank" rel="noopener noreferrer">ollama.com</a></li>
                <li>Start Ollama (it runs on port 11434)</li>
                <li>Pull a model: <code>ollama pull llama3.2</code></li>
                <li>Click "Refresh" above</li>
              </ol>
            </div>
          )}
        </section>

        {/* About */}
        <section className="settings-section">
          <h2 className="settings-section-title">About</h2>
          <div className="settings-row">
            <label className="settings-label">Version</label>
            <span className="settings-value">0.1.0</span>
          </div>
          <div className="settings-row">
            <label className="settings-label">Architecture</label>
            <span className="settings-value">Tauri + React + SQLite</span>
          </div>
        </section>
      </div>
    </div>
  );
}
