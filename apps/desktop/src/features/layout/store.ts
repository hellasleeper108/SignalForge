import { create } from "zustand";
import type { Entity } from "@signalforge/shared";

type View = "graph" | "timeline" | "map" | "evidence" | "notebook";

interface WorkspaceState {
  activeCaseId?: string;
  selectedEntity?: Entity;
  activeView: View;
  query: string;
  commandOpen: boolean;
  setActiveCaseId: (id: string) => void;
  selectEntity: (entity?: Entity) => void;
  setActiveView: (view: View) => void;
  setQuery: (query: string) => void;
  setCommandOpen: (open: boolean) => void;
}

export const useWorkspace = create<WorkspaceState>((set) => ({
  activeView: "graph",
  query: "",
  commandOpen: false,
  setActiveCaseId: (activeCaseId) => set({ activeCaseId }),
  selectEntity: (selectedEntity) => set({ selectedEntity }),
  setActiveView: (activeView) => set({ activeView }),
  setQuery: (query) => set({ query }),
  setCommandOpen: (commandOpen) => set({ commandOpen })
}));
