import { useState, useRef, useEffect } from "react";
import { useOllamaStatus, useChats, useChatMessages } from "../../hooks";
import * as api from "../../lib/api";
import "../../styles/chat.css";

interface ChatPanelProps {
  chatId: string | null;
  onChatSelect: (chatId: string | null) => void;
  contextNoteId?: string | null;
}

export default function ChatPanel({ chatId, onChatSelect, contextNoteId }: ChatPanelProps) {
  const { status: ollamaStatus, loading: ollamaLoading } = useOllamaStatus();
  const { chats, refresh: refreshChats } = useChats();
  const { messages, refresh: refreshMessages } = useChatMessages(chatId);
  const [input, setInput] = useState("");
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selectedModel, setSelectedModel] = useState<string>("");
  const [savedModel, setSavedModel] = useState<string | null>(null);
  const messagesEndRef = useRef<HTMLDivElement>(null);

  // Restore the last-used model from app settings.
  useEffect(() => {
    api.getAppSetting("chat_model").then(setSavedModel).catch(console.error);
  }, []);

  // Auto-select model: saved preference first, otherwise the first available.
  useEffect(() => {
    if (ollamaStatus.models.length > 0 && !selectedModel) {
      const preferred =
        savedModel && ollamaStatus.models.includes(savedModel)
          ? savedModel
          : ollamaStatus.models[0];
      setSelectedModel(preferred);
    }
  }, [ollamaStatus.models, selectedModel, savedModel]);

  // Auto-scroll to bottom
  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages]);

  const handleSend = async () => {
    if (!input.trim() || sending) return;
    const msg = input.trim();
    setInput("");
    setSending(true);
    setError(null);

    try {
      const response = await api.chatSendMessage(
        msg,
        chatId === "new" ? undefined : (chatId ?? undefined),
        contextNoteId ?? undefined,
        selectedModel || undefined
      );
      // If this was a new chat, select the returned chat_id
      if ((!chatId || chatId === "new") && response.chat_id) {
        onChatSelect(response.chat_id);
        refreshChats();
      }
      refreshMessages();
    } catch (err) {
      console.error("Chat error:", err);
      setError(typeof err === "string" ? err : "Failed to send message. Check that Ollama is running.");
      setInput(msg); // restore the message so it isn't lost
    } finally {
      setSending(false);
    }
  };

  const handleDeleteChat = async (cid: string) => {
    try {
      await api.deleteChat(cid);
      if (chatId === cid) onChatSelect(null);
      refreshChats();
    } catch (err) {
      console.error("Delete chat error:", err);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  // Chat list view
  if (!chatId) {
    return (
      <div className="chat-panel">
        <div className="view-header">
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <h1>AI Chat</h1>
            <button className="btn-primary" onClick={() => onChatSelect("new")}>
              + New Chat
            </button>
          </div>
        </div>
        <div className="view-body">
          {/* Ollama status */}
          <div className="chat-status">
            {ollamaLoading ? (
              <span className="text-muted">Checking Ollama...</span>
            ) : ollamaStatus.available ? (
              <span className="chat-status-online">
                ● Ollama connected ({ollamaStatus.models.length} models)
              </span>
            ) : (
              <div className="chat-status-offline">
                <span>● Ollama not available</span>
                <p className="text-muted" style={{ marginTop: "4px", fontSize: "12px" }}>
                  Install & start Ollama: <a href="https://ollama.com" target="_blank" rel="noopener noreferrer">ollama.com</a>
                </p>
              </div>
            )}
          </div>

          {/* Chat history */}
          {chats.length === 0 ? (
            <div className="empty-state">
              <p>No conversations yet.</p>
              <p className="text-muted">Start a new chat to talk with your local AI.</p>
            </div>
          ) : (
            <div className="chat-list">
              {chats.map((chat) => (
                <div key={chat.id} className="chat-list-item">
                  <button
                    className="chat-list-button"
                    onClick={() => onChatSelect(chat.id)}
                  >
                    <span className="chat-list-title">{chat.title}</span>
                    <span className="chat-list-date">
                      {new Date(chat.updated_at).toLocaleDateString()}
                    </span>
                  </button>
                  <button
                    className="chat-list-delete"
                    onClick={() => handleDeleteChat(chat.id)}
                    title="Delete chat"
                  >
                    ×
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    );
  }

  // Active chat view
  return (
    <div className="chat-panel chat-active">
      <div className="chat-toolbar">
        <button className="btn-secondary" onClick={() => onChatSelect(null)}>
          ← Chats
        </button>
        {ollamaStatus.models.length > 0 && (
          <select
            className="chat-model-select"
            value={selectedModel}
            onChange={(e) => {
              setSelectedModel(e.target.value);
              api.setAppSetting("chat_model", e.target.value).catch(console.error);
            }}
          >
            {ollamaStatus.models.map((m) => (
              <option key={m} value={m}>{m}</option>
            ))}
          </select>
        )}
      </div>

      <div className="chat-messages">
        {chatId === "new" && messages.length === 0 && (
          <div className="chat-welcome">
            <h2>New Conversation</h2>
            <p className="text-muted">
              Ask anything about your notes, get writing help, or brainstorm ideas.
            </p>
          </div>
        )}
        {messages.map((msg) => (
          <div key={msg.id} className={`chat-message chat-message-${msg.role}`}>
            <div className="chat-message-role">
              {msg.role === "user" ? "You" : "AI"}
            </div>
            <div className="chat-message-content">
              {msg.content}
            </div>
          </div>
        ))}
        {sending && (
          <div className="chat-message chat-message-assistant">
            <div className="chat-message-role">AI</div>
            <div className="chat-message-content chat-typing">Thinking...</div>
          </div>
        )}
        {error && (
          <div className="chat-error" role="alert">
            {error}
          </div>
        )}
        <div ref={messagesEndRef} />
      </div>

      <div className="chat-input-area">
        <textarea
          className="chat-input"
          placeholder={ollamaStatus.available ? "Ask something..." : "Ollama is not running..."}
          value={input}
          onChange={(e) => setInput(e.target.value)}
          onKeyDown={handleKeyDown}
          disabled={!ollamaStatus.available || sending}
          rows={2}
        />
        <button
          className="btn-primary chat-send"
          onClick={handleSend}
          disabled={!ollamaStatus.available || sending || !input.trim()}
        >
          {sending ? "..." : "Send"}
        </button>
      </div>
    </div>
  );
}
