import { useState } from "react";
import * as api from "../../lib/api";
import "../../styles/inbox.css";

interface InboxViewProps {
  onNoteCreated: () => void;
}

export default function InboxView({ onNoteCreated }: InboxViewProps) {
  const [title, setTitle] = useState("");
  const [content, setContent] = useState("");
  const [saving, setSaving] = useState(false);

  const handleCapture = async () => {
    if (!title.trim() && !content.trim()) return;

    setSaving(true);
    try {
      const noteTitle = title.trim() || "Quick capture";
      await api.createNote(noteTitle);
      setTitle("");
      setContent("");
      onNoteCreated();
    } catch (err) {
      console.error("Capture error:", err);
    } finally {
      setSaving(false);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
      e.preventDefault();
      handleCapture();
    }
  };

  return (
    <div>
      <div className="view-header">
        <h1>Inbox</h1>
      </div>
      <div className="view-body">
        <div className="inbox-capture">
          <input
            type="text"
            className="inbox-title"
            placeholder="Note title..."
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            onKeyDown={handleKeyDown}
            autoFocus
          />
          <textarea
            className="inbox-content"
            placeholder="Quick capture... (⌘+Enter to save)"
            value={content}
            onChange={(e) => setContent(e.target.value)}
            onKeyDown={handleKeyDown}
            rows={4}
          />
          <div className="inbox-actions">
            <button
              className="btn-primary"
              onClick={handleCapture}
              disabled={saving}
            >
              {saving ? "Saving..." : "Capture"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
