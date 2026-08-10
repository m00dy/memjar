import { useEffect, useRef, useState } from "react";
import * as api from "../../lib/api";
import type { NoteListItem, View } from "../../types";
import "../../styles/palette.css";

interface CommandPaletteProps {
  onClose: () => void;
  onOpenNote: (id: string, filePath: string) => void;
  onNavigate: (view: View) => void;
  onCreateNote: () => void;
}

interface ActionItem {
  id: string;
  label: string;
  run: () => void;
}

export default function CommandPalette({
  onClose,
  onOpenNote,
  onNavigate,
  onCreateNote,
}: CommandPaletteProps) {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<NoteListItem[]>([]);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  useEffect(() => {
    if (!query.trim()) {
      setResults([]);
      return;
    }
    const timeout = setTimeout(async () => {
      try {
        const notes = await api.searchNotes(query);
        setResults(notes);
      } catch (err) {
        console.error("Palette search error:", err);
      }
    }, 150);
    return () => clearTimeout(timeout);
  }, [query]);

  const actions: ActionItem[] = [
    { id: "create", label: "Create new note…", run: onCreateNote },
    { id: "view-inbox", label: "Go to Inbox", run: () => onNavigate("inbox") },
    { id: "view-today", label: "Go to Today", run: () => onNavigate("today") },
    { id: "view-notes", label: "Go to Notes", run: () => onNavigate("notes") },
    { id: "view-calendar", label: "Go to Calendar", run: () => onNavigate("calendar") },
    { id: "view-projects", label: "Go to Projects", run: () => onNavigate("projects") },
    { id: "view-tags", label: "Go to Tags", run: () => onNavigate("tags") },
    { id: "view-search", label: "Go to Search", run: () => onNavigate("search") },
    { id: "view-chat", label: "Go to AI Chat", run: () => onNavigate("chat") },
    { id: "view-settings", label: "Go to Settings", run: () => onNavigate("settings") },
  ];

  const q = query.trim().toLowerCase();
  const visibleActions = q
    ? actions.filter((a) => a.label.toLowerCase().includes(q))
    : actions;

  return (
    <div
      className="palette-overlay"
      onClick={onClose}
    >
      <div
        className="palette"
        onClick={(e) => e.stopPropagation()}
      >
        <input
          ref={inputRef}
          className="palette-input"
          placeholder="Jump to a view, action, or note…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Escape") onClose();
          }}
        />
        <div className="palette-body">
          <div className="palette-section-label">Actions</div>
          {visibleActions.map((action) => (
            <button
              key={action.id}
              className="palette-item"
              onClick={() => {
                action.run();
                onClose();
              }}
            >
              {action.label}
            </button>
          ))}
          {results.length > 0 && (
            <>
              <div className="palette-section-label">Notes</div>
              {results.map((note) => (
                <button
                  key={note.id}
                  className="palette-item"
                  onClick={() => {
                    onOpenNote(note.id, note.file_path);
                    onClose();
                  }}
                >
                  📝 {note.title}
                  {note.project && <span className="badge">{note.project}</span>}
                </button>
              ))}
            </>
          )}
        </div>
      </div>
    </div>
  );
}
