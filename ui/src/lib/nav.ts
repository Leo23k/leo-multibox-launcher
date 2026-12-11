import { create } from "zustand";

export type Page = "library" | "profiles" | "monitor" | "windows" | "settings";

interface NavState {
  page: Page;
  setPage: (p: Page) => void;
  selectedAppId: number | null;
  selectApp: (id: number | null) => void;
}

export const useNav = create<NavState>((set) => ({
  page: "library",
  setPage: (page) => set({ page }),
  selectedAppId: null,
  selectApp: (selectedAppId) => set({ selectedAppId }),
}));
