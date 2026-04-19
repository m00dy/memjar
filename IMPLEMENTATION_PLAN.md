# Memjar: Detailed Implementation & Execution Plan

Based on the `technical_design.md` and repository constraints, this document outlines a phased implementation plan for Memjar, an AI-assisted, local-first note and task management desktop application built with Tauri, React, SQLite, and Ollama.

## Phase 1: Foundation Architecture & Tooling

**Objective:** Set up the basic Tauri + React shell, strict IPC boundary, and local SQLite database.

1.  **Repository Setup & Strict IPC:**
    *   Initialize Tauri v2 with React and Vite.
    *   Setup strict ESLint/Clippy rules enforcing separation of concerns. (Frontend MUST NOT use Node.js `fs` or `path`).
    *   Create strongly typed TypeScript bindings for all `invoke` commands.
2.  **Database Initialization (SQLite):**
    *   Initialize SQLite via `rusqlite` (or `sqlx`) on the Rust backend.
    *   Implement the schema: `notes`, `note_tags`, `tasks`, `task_tags`, `links`, `chats`, `chat_messages`, `app_state`.
    *   Add a robust migration runner.
3.  **Basic Workspace Selection:**
    *   Rust command to pick a local folder via native OS dialog.
    *   Store the path in `app_state` (or OS config directory) so it persists on startup.
4.  **Testing Infrastructure:**
    *   Setup Vitest and standard mocks for `@tauri-apps/api/core` `invoke`.
    *   Setup Playwright for core E2E flows.
    *   Write initial `cargo test` suites for DB connection and migrations.

**Corner Cases Handled:**
*   *Missing/Corrupted DB file:* Implement graceful recovery and auto-recreation of the `.db` file in the workspace `.memjar` directory.
*   *No workspace selected on first boot:* Default to a standard onboarding view, ensuring we don't drop users into empty UI.

---

## Phase 2: File System Synchronization & Indexing

**Objective:** Ensure the SQLite database perfectly mirrors the Markdown files in the workspace without UI blocking.

1.  **File System Watcher (Rust):**
    *   Implement a background Rust thread using `notify` crate to watch the workspace directory.
    *   Debounce rapid file saves to prevent SQL thrashing.
2.  **The Indexer Engine:**
    *   Parse Markdown (via a Rust-based Markdown parser like `pulldown-cmark` or custom regex for speed) to extract:
        *   YAML Frontmatter (title, project, tags, dates).
        *   Tasks (checkbox states, due dates, priority).
        *   Wikilinks / Backlinks (`[[Note Name]]`).
    *   Calculate `content_hash` for each file to skip redundant DB updates.
3.  **UI Syncing:**
    *   Emit Tauri events (`tauri::Emitter`) when the index updates, so the React frontend queries the latest data and re-renders lists.

**Corner Cases Handled:**
*   *Index Drift / External Modifications:* A user edits files via VS Code or Obsidian. The file watcher detects this and silently updates the DB.
*   *Massive Workspaces:* Initial indexing on a repo with 10k+ files could block. The indexer must run asynchronously on a separate OS thread, batching SQLite `INSERT`s in transactions.
*   *Unsupported File Types:* Explicitly ignore non-text or binary files inside the watcher to avoid crashes.

---

## Phase 3: The Editor & Knowledge Layer

**Objective:** Implement the Markdown editor experience and main navigation notes list.

1.  **Editor Adapter Implementation:**
    *   Wrap `MDXEditor` in a `MemJarEditor` component interface.
    *   Implement saving via a throttled React hook that emits an `invoke('save_note', { id, content })`.
    *   Support standard Markdown editing, image drops, and wikilink autocompletion.
2.  **Notes List UI:**
    *   React components for Left Sidebar and Main Content area.
    *   Implement standard sorting (alphabetical, recently updated).
3.  **Attachment Handling:**
    *   Intercept image paste/drag.
    *   Send blob to Rust via IPC to save to `<workspace>/attachments/`.
    *   Insert `![alt](attachments/... )` link into MDXEditor.

**Corner Cases Handled:**
*   *Editor Lock-in / Fast Library Updates:* The `MemJarEditor` component abstracts away MDXEditor-specific props. If replaced with ProseMirror or CodeMirror later, the rest of the app doesn't change.
*   *Concurrent Edits:* User edits file in Notepad while typing in MemJar. Implement a file hash check before saving. If changed externally, prompt the user ("File modified externally. Overwrite or Reload?").

---

## Phase 4: Execution Layer (Tasks & Metadata)

**Objective:** Extract, display, and manage tasks embedded within notes.

1.  **Task Extraction & Round-Tripping (Crucial):**
    *   Rust logic to accurately find line numbers or byte offsets for tasks.
    *   When a user clicks a checkbox in the "Today" UI, Rust must read the file, precisely mutate *only* that checkbox string (e.g., `- [ ]` to `- [x]`), and write back without altering formatting.
2.  **Metadata Parsing:**
    *   Parse inline text for attributes: `due:: 2026-04-18`, `priority:: high`.
3.  **Action Dashboards:**
    *   Build the `Today`, `Inbox`, and `Project` view SQL queries.
    *   Render task lists that link directly back to the source note.

**Corner Cases Handled:**
*   *Markdown-Task Round Tripping:* Using naive regex replace can accidentally check a box inside a code block. The parser must strictly identify top-level list items.
*   *Malformed Metadata:* If the user types `due:: yesterday`, the parser should gracefully ignore it or mark as invalid rather than failing the whole file.

---

## Phase 5: Search & Discovery

**Objective:** Instant, full-text search across the workspace.

1.  **FTS5 Implementation:**
    *   Enable SQLite FTS5 extension.
    *   Create virtual tables for full-text search over `title` and `content`.
2.  **Search UI (Ombibox / Command Palette):**
    *   Triggered via `Cmd+K` / `Ctrl+K`.
    *   Combined results: Notes, Tasks, Tags, Projects.
    *   Support operators (e.g., `tag:ops`, `is:open`).

**Corner Cases Handled:**
*   *Stale Search Results:* Querying right after a keystroke might miss un-indexed changes. The editor's in-memory state should optimally augment DB search results for the currently active note.

---

## Phase 6: Desktop Polish & Tray Capabilities

**Objective:** Deep OS integration for quick capture and background utility.

1.  **System Tray Lifecycle:**
    *   Add Tauri Tray icon to macOS/Windows/Linux.
    *   Map window close to `hide` instead of `quit()`.
2.  **Global Shortcuts & Quick Capture:**
    *   Register a global shortcut (e.g., `Cmd+Shift+N`).
    *   Create a secondary Tauri window for "Quick Capture". It opens instantly, sends text to an "Inbox" note via Rust, and closes.
3.  **UI Polish:**
    *   Implement the "calm, neutral" design spec without heavy CSS frameworks. Ensure pure keyboard navigability.

**Corner Cases Handled:**
*   *Multi-monitor bounds:* Ensure the Quick Capture window spawns on the active monitor where the mouse/focus is.
*   *Tray quitting:* Ensure background DB syncs are gracefully paused and flushed to disk before the tray `Quit` action kills the process.

---

## Phase 7: Local AI Integration (Ollama)

**Objective:** AI Copilot restricted strictly to local data using Ollama.

1.  **Ollama REST Client (Rust/React):**
    *   Ping local `http://127.0.0.1:11434` to verify Ollama status.
    *   Fetch available installed models.
2.  **AI specific Tooling / Prompts:**
    *   Implement Chat Side Panel in React.
    *   Provide contexts dynamically: "Current Selection", "Current Note".
    *   Implement "Insert at Cursor" and "Replace Selection" commands linking the Chat UI back to the `MemJarEditor` reference.
3.  **Local RAG (Future-proofing):**
    *   Store chat histories in SQLite so old conversations aren't lost.

**Corner Cases Handled:**
*   *AI Overreach (Strictly Addressed):* All AI actions are explicitly approved by the user. AI never gets "agentic" write permissions to the file system without a UI button click.
*   *Ollama Not Installed / Down:* Detect connection refused and gracefully show instructions to download & start Ollama, rather than throwing generic network errors.
*   *Context Limits:* Truncate massive notes before sending to Ollama to prevent API `400 Bad Request` or massive memory spikes on the user's GPU.

---

## Testing Strategy Validation (Per Repository Instructions)

*   **Rust (Unit):** Testing AST parsing, Markdown replacements, and SQlite indexing locally. No physical filesystem manipulation during these tests (use in-memory SQLite and mock strings).
*   **React (Unit):** `vi.mock("@tauri-apps/api/core")` to simulate `invoke` responses for testing Editor UI state, Task ticking UI, and Chat rendering.
*   **Playwright (E2E):** Boot the actual compiled Tauri app against a temporary workspace folder to verify end-to-end task completion, file creation, and index updates.
