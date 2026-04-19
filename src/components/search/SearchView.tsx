import { useState } from "react";
import { useSearch } from "../../hooks";
import "../../styles/search.css";

interface SearchViewProps {
  initialQuery: string;
  onNoteClick: (id: string, filePath: string) => void;
}

export default function SearchView({
  initialQuery,
  onNoteClick,
}: SearchViewProps) {
  const [query, setQuery] = useState(initialQuery);
  const { results, loading } = useSearch(query);

  return (
    <div>
      <div className="view-header">
        <h1>Search</h1>
      </div>
      <div className="view-body">
        <input
          type="text"
          className="search-input"
          placeholder="Search notes, tasks, tags..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          autoFocus
        />

        {loading && <p className="text-muted">Searching...</p>}

        {!loading && query.trim() && results.length === 0 && (
          <p className="text-muted">No results found.</p>
        )}

        {results.length > 0 && (
          <div className="search-results">
            {results.map((note) => (
              <button
                key={note.id}
                className="note-card"
                onClick={() => onNoteClick(note.id, note.file_path)}
              >
                <div className="note-card-header">
                  <span className="note-title">{note.title}</span>
                  {note.project && (
                    <span className="badge">{note.project}</span>
                  )}
                </div>
                <div className="note-card-meta">
                  <span className="note-date">
                    {new Date(note.updated_at).toLocaleDateString()}
                  </span>
                </div>
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
