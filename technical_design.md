# Memjar Design Specification

## Overview

Memjar is a local-first desktop application for note taking, task management, and AI-assisted knowledge work.
It is designed to feel fast, calm, and hard to break.
The product combines plain Markdown notes, indexed task management, and local AI chat through Ollama.

The chosen technical foundation is:

- Tauri v2 for the desktop shell and native OS integration, including tray behavior and window control.[cite:55][cite:57]
- React for the application UI.
- SQLite for indexing, search, metadata, task views, and chat session storage.
- Markdown files as the source of truth for user content.
- MDXEditor for the note editor, because it is a React-native Markdown editor that works directly with Markdown strings and editor refs.[cite:60][cite:63]
- Ollama JavaScript client and local Ollama API for chat, rewriting, and workspace-aware AI actions.[cite:61][cite:13]

Memjar should not be a Notion clone, block editor clone, or cloud-first collaboration tool.
It should be a personal workbench that stays simple on day one and scales without forcing users into a proprietary content model.

## Product Thesis

Most note tools fail in one of three ways:

- Great writing tools, weak execution layer.
- Great task tools, bad long-form thinking.
- Great AI demos, no durable knowledge model.

Memjar solves this by making Markdown the durable layer, tasks a first-class indexed layer, and AI a scoped assistant rather than the center of the product.

The product should feel like this:

- As easy to capture into as Apple Notes.
- As durable and portable as Obsidian-style Markdown workflows.[cite:1][cite:15]
- As actionable as a lightweight Todoist.
- As context-aware as a local AI copilot.

## Product Principles

### 1. Local first

User content lives in normal files on disk.
The app database can always be rebuilt from the file system.
No core function should depend on a cloud backend.

### 2. Markdown first

Every note is a Markdown document.
Users can open, edit, sync, back up, or migrate their notes without Memjar.
Formatting power should come from Markdown and structured metadata, not a proprietary block format.

### 3. Tasks inside notes

Tasks are written with Markdown checkbox syntax and enriched with metadata.
This matches established Markdown task workflows, including task extraction and query-based views used in tools like Obsidian and Logseq.[cite:1][cite:2][cite:15]

### 4. AI as an assistant, not a replacement

AI should help users understand, rewrite, summarize, and operationalize their notes.
It should not silently rewrite documents, invent structure, or hide the underlying content model.

### 5. One obvious place to start

A new user should understand the app within 30 seconds.
The system should always offer a clear next action through Inbox, Today, or Search.

## Primary User Experience

The app should revolve around five top-level concepts:

- Note
- Task
- Project
- Tag
- Chat

A user should be able to do these things immediately:

- Capture a quick note.
- Add a task from anywhere.
- Open Today and see what matters now.
- Search the workspace.
- Ask AI about the current note or selected text.

## Main Navigation

The UI should stay stable and predictable.
The recommended shell is a three-part layout:

- Left sidebar for navigation and saved views.
- Main content area for lists, documents, and results.
- Optional right panel for task metadata, backlinks, AI chat, or note info.

Primary navigation:

- Inbox
- Today
- Notes
- Projects
- Tags
- Search
- AI Chat
- Settings

The default view after onboarding should be Today or Inbox.
The app should never drop users into an empty advanced dashboard.

## Core Screens

### Inbox

Inbox is the fastest capture surface.
It should support:

- Plain text capture.
- Task capture.
- Paste links.
- Quick note creation.
- Quick project assignment.

Rules:

- No required fields.
- Minimal metadata at capture time.
- Fast keyboard flow.

### Today

Today is the action dashboard.
It should aggregate:

- Overdue tasks.
- Due today tasks.
- Scheduled today tasks.
- Pinned tasks.
- Recently active notes.

This is the most important operational screen.
It must feel calm, legible, and low-friction.

### Notes

Notes is the file-backed knowledge layer.
It should support:

- Folder tree or workspace tree.
- Tag browsing.
- Project grouping.
- Favorites and recents.
- Full-text search.
- Backlinks.

### Note Editor

The editor is the center of the product.
It should use MDXEditor as the primary editing surface.[cite:60][cite:63]

Required editor capabilities:

- Clean Markdown editing.
- Rich formatting without breaking Markdown portability.
- Slash commands for inserts.
- Keyboard-friendly task creation.
- Paste handling for links and files.
- Split or toggle preview mode.
- Read mode for distraction-free viewing.

The editor should favor clarity over feature theater.
Avoid floating toolbars everywhere, noisy inline AI, or block handles.

### Task View

Tasks are extracted from notes and indexed in SQLite.
Task views should include:

- Today
- Upcoming
- All open
- Waiting
- Completed
- By project
- By tag
- By priority

A task click should open the source note and scroll to the task.
The source note remains canonical.

### AI Chat

AI chat is a side panel and a full view.
It should support four modes:

- Ask, general Q&A about a note, project, or workspace.
- Edit, rewrite selected text.
- Plan, turn rough notes into tasks or outlines.
- Retrieve, answer from workspace context.

The AI experience should stay explicit.
Users should always know:

- What context was sent.
- Which note or selection was used.
- Whether the result will insert text, suggest text, or create tasks.

## Markdown Content Model

Markdown files are the source of truth.
Each note may contain frontmatter and inline task metadata.

Example note:

```md
---
id: note_01
title: Launch plan
project: samebatch
tags: [ops, launch]
createdAt: 2026-04-15T21:30:00Z
updatedAt: 2026-04-15T21:30:00Z
---

# Launch plan

## Notes
Draft pricing page copy.

## Tasks
- [ ] Review checkout flow
  due:: 2026-04-18
  priority:: high
  status:: next
```

### Frontmatter fields

Recommended core fields:

- `id`
- `title`
- `createdAt`
- `updatedAt`
- `project`
- `tags`
- `archived`
- `pinned`

Optional fields:

- `aliases`
- `status`
- `source`
- `reviewAt`
- `template`

### Task metadata

Task metadata should be parseable from indented lines or inline shorthand.
Recommended fields:

- `due`
- `scheduled`
- `priority`
- `status`
- `project`
- `tags`
- `assignee`
- `completedAt`

The parser should accept incomplete data.
A user should still be able to write a plain `- [ ]` line with no extra metadata.

## Data Architecture

Memjar should use a dual-layer data model.

### Layer 1: File system

This is the durable content layer.
It includes:

- Markdown note files.
- Attachment files.
- Optional workspace config files.

### Layer 2: SQLite index

This is the performance layer.
It exists to support:

- Full-text search.
- Task views.
- Backlinks.
- Note metadata queries.
- Recent history.
- Chat session history.
- AI indexing and embeddings later.

If the SQLite database is deleted, Memjar should be able to rebuild it by re-scanning the workspace.

## SQLite Schema Outline

This is a suggested schema direction, not final SQL.

### notes

Fields:

- `id`
- `file_path`
- `title`
- `project`
- `created_at`
- `updated_at`
- `archived`
- `pinned`
- `content_hash`
- `word_count`
- `task_open_count`
- `task_done_count`

### note_tags

Fields:

- `note_id`
- `tag`

### tasks

Fields:

- `id`
- `note_id`
- `block_ref`
- `text`
- `status`
- `priority`
- `project`
- `due_at`
- `scheduled_at`
- `completed_at`
- `position`
- `is_recurring`

### task_tags

Fields:

- `task_id`
- `tag`

### links

Fields:

- `source_note_id`
- `target_note_id`
- `raw_target`
- `link_type`

### chats

Fields:

- `id`
- `scope_type`
- `scope_ref`
- `title`
- `created_at`
- `updated_at`
- `model`

### chat_messages

Fields:

- `id`
- `chat_id`
- `role`
- `content`
- `context_json`
- `created_at`

### app_state

Fields:

- `key`
- `value_json`

## Search and Indexing

Memjar should index files continuously but quietly.

Recommended behavior:

- Watch the workspace for file changes.
- Debounce rapid saves.
- Re-parse only changed files.
- Update affected note, task, and link rows.
- Keep search instant.

Search should support:

- Full-text content search.
- Title search.
- Tag search.
- Project search.
- Task-only search.
- Filter chips such as `tag:`, `project:`, `due:`, `is:open`.

## AI Architecture

Ollama runs locally and is accessed through the Ollama JavaScript client or compatible local API calls.[cite:61][cite:13]
The documented chat flow supports structured message history and chat requests, which is enough for note-based assistant features.[cite:61][cite:13]

### AI scopes

Memjar should support these scopes:

- Current selection
- Current note
- Current folder or project
- Search results
- User-picked notes

The app should never default to sending the entire workspace without the user knowing.

### AI actions for MVP

1. Ask about this note.
2. Summarize this note.
3. Rewrite selected text.
4. Turn note into tasks.
5. Explain linked notes.
6. Search workspace, then answer.

### AI result types

AI should return explicit result categories:

- Plain answer
- Markdown patch suggestion
- Task suggestions
- Summary block
- Title suggestions

### AI insertion rules

Never silently mutate a note.
Every content change should be one of these:

- Copy to clipboard.
- Insert at cursor.
- Replace selected text after confirmation.
- Append as a new section.
- Create a new note.

## Tauri Responsibilities

Tauri should own all native and OS-level behavior.
That includes system tray support, window lifecycle, filesystem access, and Rust-side commands.[cite:55][cite:57]

Recommended Rust-side responsibilities:

- Read and write workspace files.
- Watch the file system.
- Manage SQLite connections.
- Expose search and query commands.
- Manage app windows.
- Register global shortcuts.
- Own tray icon lifecycle and tray menu behavior.
- Handle startup, hide, show, and quit semantics.

## Tray and Window Behavior

The system tray is a core product feature, not an afterthought.
Tauri v2 supports creating tray icons, menu items, and tray event handling for desktop applications.[cite:55][cite:57]

### Tray menu

Recommended tray actions:

- Open Memjar
- Quick Capture
- Today
- AI Chat
- Pause indexing
- Resume indexing
- Settings
- Quit

### Window behavior

Recommended defaults:

- Closing the main window hides the app to tray.
- Quitting from the tray fully exits.
- Startup can optionally launch hidden to tray.
- A global shortcut opens Quick Capture.

### Quick Capture window

Quick Capture should be a small focused window.
It should support:

- New note
- New task
- Paste text into Inbox
- Create and dismiss fast

This window should open in under a second and never require full app navigation.

## React Application Structure

Recommended frontend areas:

- `app-shell`
- `navigation`
- `editor`
- `tasks`
- `search`
- `chat`
- `settings`
- `shared-ui`
- `state`
- `lib`

Suggested state split:

- UI state in a lightweight client store.
- Query and async state through a structured data layer.
- File-backed and DB-backed operations behind typed service modules.

The UI should not talk directly to raw SQL rows.
It should consume typed domain models.

## Suggested Project Structure

```text
memjar/
  src-tauri/
    src/
      commands/
        notes.rs
        tasks.rs
        search.rs
        chat.rs
        tray.rs
        windows.rs
        settings.rs
      db/
        mod.rs
        schema.rs
        migrations.rs
      indexer/
        mod.rs
        parser.rs
        watcher.rs
      models/
        note.rs
        task.rs
        chat.rs
      main.rs
    icons/
    tauri.conf.json
  src/
    app/
      App.tsx
      routes/
    components/
      shell/
      notes/
      tasks/
      chat/
      search/
      editor/
      shared/
    features/
      inbox/
      today/
      projects/
      tags/
      settings/
    hooks/
    lib/
      api/
      parsing/
      markdown/
      ollama/
    state/
    styles/
    types/
  workspace/
  output/
```

## Editor Integration Plan

MDXEditor should be wrapped behind a Memjar editor adapter.
This is important because editor libraries change faster than the rest of the app.

The adapter layer should provide:

- Load Markdown string.
- Save Markdown string.
- Read current selection.
- Replace selection.
- Insert block.
- Toggle preview mode.
- Trigger AI actions on selection.

This separation prevents the entire product from becoming tightly coupled to one editor implementation.

## Task UX Rules

Task management should be powerful but not noisy.

Rules:

- A checkbox line is enough to create a task.
- Metadata is progressive, not mandatory.
- The note remains the source location.
- Task views are generated, not manually curated.
- Completing a task updates both the note and the index.

Task states:

- `todo`
- `next`
- `waiting`
- `done`
- `canceled`

Priority levels:

- `low`
- `normal`
- `high`
- `urgent`

## Search UX Rules

Search should be one of the best parts of the app.

Requirements:

- Open from a single shortcut.
- Return notes, tasks, tags, and projects in one unified result view.
- Allow narrowing by filter chips.
- Support fuzzy title search and full-text content search.
- Show keyboard actions in results.

The command palette and search can share the same surface if the interaction stays clear.

## Design Direction

The visual design should be calm, text-first, and compact.
It should not look like a startup landing page wrapped into a desktop app.

Design principles:

- Left-aligned content by default.
- Dense but readable layout.
- Clear hierarchy through spacing and typography, not decoration.
- Neutral surfaces with one restrained accent.
- Minimal empty chrome.
- Strong keyboard accessibility.

Avoid:

- Big gradient hero aesthetics.
- Loud card grids.
- Decorative blobs.
- Overbuilt AI chrome.
- Too many panels open at once.

## Default Layout Recommendation

### Sidebar

Contains:

- App logo
- Inbox
- Today
- Notes
- Projects
- Tags
- Saved views
- Settings

### Main pane

Contains:

- Current list or note editor
- Search results
- Task list views

### Right panel

Contextual panel for:

- AI chat
- Task details
- Backlinks
- Note metadata

The right panel should be collapsible.
The app must still feel complete with it closed.

## Keyboard Model

Memjar should be excellent from the keyboard.

Recommended shortcuts:

- Quick capture
- Global search
- Toggle sidebar
- Toggle right panel
- New note
- New task
- Open Today
- Open Inbox
- Ask AI on selection

Power use should feel faster over time, not more complicated.

## Attachments

Attachments should be stored in a predictable workspace directory.
The app should support drag-and-drop, paste image, and file linking.

Recommended behavior:

- Store assets under `attachments/`.
- Use deterministic file naming.
- Insert relative Markdown links.
- Preserve portability when moving the workspace.

## Sync and Backup Position

Memjar should launch without built-in sync.
That is a deliberate product decision.

Version 1 should rely on:

- Normal file backups
- Git if users want it
- Syncthing, Dropbox, iCloud, or similar external sync tools

This keeps the core architecture clean.
Cloud sync can come later if needed.

## Security and Privacy Position

The core privacy story is local AI and local data.
Ollama keeps model execution on the user's machine, and the app can talk to the local chat endpoint without sending prompts to a hosted provider.[cite:61][cite:13]

Rules:

- No background upload of notes.
- No hidden cloud sync.
- Clear visibility into AI context.
- Clear model selection.
- Easy export and backup.

## MVP Scope

### Must ship

- Local workspace selection
- Markdown note creation and editing
- SQLite indexing
- Task extraction from Markdown
- Today and Inbox views
- Search
- Backlinks
- Tag and project views
- Ollama chat on current note and selection
- Tray icon and quick capture window
- Autosave and rebuild index

### Should wait

- Collaboration
- Multi-user sync
- Mobile apps
- Published web sharing
- Complex automation agents
- Heavy plugin ecosystem
- Advanced calendar integrations

## Implementation Order

### Phase 1

Foundation:

- Tauri shell
- React shell
- Workspace selection
- File read and write
- SQLite setup
- Indexer skeleton

### Phase 2

Knowledge layer:

- Notes list
- MDXEditor integration
- Autosave
- Tag parsing
- Backlinks
- Search

### Phase 3

Execution layer:

- Task parsing
- Today view
- Task filters
- Task completion sync
- Quick capture

### Phase 4

AI layer:

- Ollama integration
- Note chat
- Selection rewrite
- Task generation from notes
- Search-plus-answer flow

### Phase 5

Desktop polish:

- Tray menu
- Global shortcut
- Hide to tray
- Startup behavior
- Settings and performance tuning

## Technical Risks

### 1. Markdown-task round tripping

The app must update tasks without corrupting note formatting.
This is one of the hardest implementation details.
A stable parser and patch strategy matters more than fancy UI.

### 2. Editor lock-in

If the editor becomes the product architecture, future changes become painful.
That is why the editor adapter layer is important.

### 3. Index drift

The SQLite index can drift from the file system if change detection is weak.
The fix is deterministic parsing, content hashes, and rebuild support.

### 4. AI overreach

It is easy to ship an AI layer that feels intrusive or unreliable.
The product should stay useful even if the AI panel is turned off.

## Success Criteria

Memjar succeeds if it becomes the fastest place for a user to:

- Capture a thought.
- Turn a note into action.
- Find a past idea.
- Ask questions across their own knowledge.
- Stay in flow without leaving the desktop.

A successful v1 is not the product with the most features.
It is the product that users trust enough to make their daily workspace.
