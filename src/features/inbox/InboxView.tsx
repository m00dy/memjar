import { useState } from "react";
import * as api from "../../lib/api";
import "../../styles/inbox.css";

interface InboxViewProps {
  onNoteCreated: () => void;
}

export default function InboxView({ onNoteCreated }: InboxViewProps) {
  const [title, setTitle] = useState("");
  const [content, setContent] = useState("");
  const [project, setProject] = useState("");
  const [tagsInput, setTagsInput] = useState("");
  const [saving, setSaving] = useState(false);

  const handleCapture = async () => {
    if (saving) return;
    if (!title.trim() && !content.trim()) return;

    setSaving(true);
    try {
      const noteTitle = title.trim() || "Quick capture";
      const tags = tagsInput
        .split(",")
        .map((t) => t.trim())
        .filter(Boolean);
      await api.createNote(
        noteTitle,
        project.trim() || undefined,
        tags.length > 0 ? tags : undefined,
        content.trim() || undefined
      );
      setTitle("");
      setContent("");
      setProject("");
      setTagsInput("");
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
          <div className="inbox-meta">
            <input
              type="text"
              className="inbox-title"
              placeholder="Project (optional)"
              value={project}
              onChange={(e) => setProject(e.target.value)}
            />
            <input
              type="text"
              className="inbox-title"
              placeholder="Tags, comma separated (optional)"
              value={tagsInput}
              onChange={(e) => setTagsInput(e.target.value)}
            />
          </div>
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
