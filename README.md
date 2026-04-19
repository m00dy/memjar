<h1 align="center">Memjar</h1>

<p align="center">
  <strong>Your uncompromising, local-first second brain. 🧠</strong>
</p>

<p align="center">
  Private note-taking • Integrated local AI • Powerful project tracking • 100% Offline
</p>

---

## 🛡 Serious About Privacy. Fanatical About Your Data.

Welcome to **Memjar**. We built this application because your thoughts, groundbreaking ideas, and company secrets don't belong on someone else’s server. 

In a world where every app sends your keystrokes to the cloud, Memjar is a fortress. **Zero data leaks to OpenAI, no telemetry, and absolutely no cloud lock-in.** Every byte of your notes and every AI computation runs strictly on the hardware you own. 

Your mind's extended workspace should be entirely yours. With Memjar, it finally is.

---

## ✨ Key Features

### 📝 Frictionless Note-Taking & Organization
Write in full Markdown with robust frontmatter support. Tie notes directly to actionable tasks and track your progress effortlessly. Organize your universe using Projects and Tags.

### 🤖 Local, Context-Aware AI Chat
Harness the power of AI without sacrificing privacy! Memjar integrates natively with **Ollama** runing models (like Llama 3.2, Gemma, etc.) straight from your device. 
- **Chat with your notes:** The AI automatically understands the context of the note you are currently editing.
- **Web Search & Fetch tools:** Built-in tools allow your local AI to seamlessly search DuckDuckGo or fetch and read full webpages—converting HTML to Markdown securely behind the scenes without compromising your IP address or leaking queries to big tech.

### 📅 Calendar & Task Management
Turn scattered thoughts into actionable steps. View all your note-linked tasks on a unified calendar. Organize what you need to do, day by day, month by month.

---

## 📸 See It In Action

### The Intelligent Local AI Chat
Seamlessly interact with your local models, letting them browse websites and fetch data for you.
![AI Chat](screenshots/ai_chat_ss.png)

### The Calendar View
Keep track of everything coming up, tied directly to your notes and projects.
![Calendar](screenshots/calendar_ss.png)

### Note Management
A clean, minimal, yet deeply powerful interface for all your writing.
![Notes](screenshots/notes_ss.png)

### Project Tracking
Focus on a specific goal and track associated notes and active tasks.
![Project View](screenshots/project_ss.png)

---

## 💖 Our Generous Sponsors

Memjar is proudly brought to you and supported by our amazing sponsors who believe in privacy, freedom, and incredibly powerful local-first software. Be sure to check them out!

* [**Deepwalker**](https://deepwalker.xyz)
* [**Proxybase**](https://proxybase.xyz)
* [**Karmabuilder**](https://karmabuilder.xyz)
* [**Samebatch**](https://samebatch.com)
* [**Xrayfeed**](https://xrayfeed.deepwalker.xyz)
* [**Relay by Proxybase**](https://relay.proxybase.xyz)

---

## 🚀 Getting Started

Memjar is built on a high-performance stack using **Tauri**, **Rust**, **React**, and **TypeScript**. 

### Dependencies
- [Node.js](https://nodejs.org/) & `pnpm`
- [Rust](https://rustup.rs/) (cargo)
- [Ollama](https://ollama.com/) (for AI features)

### Installation
1. Clone the repository and install frontend dependencies:
   ```bash
   pnpm install
   ```
2. Start the Tauri development app:
   ```bash
   pnpm tauri dev
   ```

*(Ensure Ollama is running in the background to experience the local AI features to their fullest!)*

---

### License
MIT License. Keep it local, keep it yours.
