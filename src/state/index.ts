import { useState, useCallback } from "react";
import type { View } from "../types";

export interface AppState {
  currentView: View;
  selectedNoteId: string | null;
  selectedNoteFilePath: string | null;
  selectedProject: string | null;
  selectedTag: string | null;
  selectedChatId: string | null;
  sidebarCollapsed: boolean;
  rightPanelOpen: boolean;
  searchQuery: string;
}

const initialState: AppState = {
  currentView: "today",
  selectedNoteId: null,
  selectedNoteFilePath: null,
  selectedProject: null,
  selectedTag: null,
  selectedChatId: null,
  sidebarCollapsed: false,
  rightPanelOpen: false,
  searchQuery: "",
};

export function useAppState() {
  const [state, setState] = useState<AppState>(initialState);

  const navigate = useCallback((view: View) => {
    setState((prev) => ({ ...prev, currentView: view }));
  }, []);

  const openNote = useCallback((id: string, filePath: string) => {
    setState((prev) => ({
      ...prev,
      currentView: "editor",
      selectedNoteId: id,
      selectedNoteFilePath: filePath,
    }));
  }, []);

  const openProject = useCallback((project: string) => {
    setState((prev) => ({
      ...prev,
      currentView: "project-detail",
      selectedProject: project,
    }));
  }, []);

  const openTag = useCallback((tag: string) => {
    setState((prev) => ({
      ...prev,
      currentView: "tag-detail",
      selectedTag: tag,
    }));
  }, []);

  const openChat = useCallback((chatId: string | null) => {
    setState((prev) => ({
      ...prev,
      currentView: "chat",
      selectedChatId: chatId,
    }));
  }, []);

  const toggleSidebar = useCallback(() => {
    setState((prev) => ({
      ...prev,
      sidebarCollapsed: !prev.sidebarCollapsed,
    }));
  }, []);

  const setSidebarCollapsed = useCallback((collapsed: boolean) => {
    setState((prev) => ({ ...prev, sidebarCollapsed: collapsed }));
  }, []);

  const toggleRightPanel = useCallback(() => {
    setState((prev) => ({
      ...prev,
      rightPanelOpen: !prev.rightPanelOpen,
    }));
  }, []);

  const setSearchQuery = useCallback((query: string) => {
    setState((prev) => ({ ...prev, searchQuery: query, currentView: "search" }));
  }, []);

  return {
    state,
    navigate,
    openNote,
    openProject,
    openTag,
    openChat,
    toggleSidebar,
    setSidebarCollapsed,
    toggleRightPanel,
    setSearchQuery,
  };
}
