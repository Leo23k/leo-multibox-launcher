import { create } from "zustand";
import { en } from "./en";
import { vi } from "./vi";

export type Lang = "en" | "vi";
export type Key = keyof typeof en;
export type Dict = { [K in Key]: string };

const dicts: Record<Lang, Dict> = { en, vi };
const STORAGE_KEY = "leo.lang";

export const isLang = (v: unknown): v is Lang => v === "en" || v === "vi";

function initialLang(): Lang {
  try {
    const v = localStorage.getItem(STORAGE_KEY);
    if (isLang(v)) return v;
  } catch { /* ignore */ }
  return "en";
}

function applyLang(lang: Lang) {
  try { localStorage.setItem(STORAGE_KEY, lang); } catch { /* ignore */ }
  document.documentElement.lang = lang;
}

export type TFn = (key: Key, vars?: Record<string, string | number>) => string;

export function translate(lang: Lang, key: Key, vars?: Record<string, string | number>): string {
  const s = dicts[lang][key] ?? en[key];
  return vars ? s.replace(/\{(\w+)\}/g, (m, k: string) => (k in vars ? String(vars[k]) : m)) : s;
}

interface LangState {
  lang: Lang;
  setLang: (l: Lang) => void;
}

export const useLang = create<LangState>((set) => ({
  lang: initialLang(),
  setLang: (lang) => { applyLang(lang); set({ lang }); },
}));

document.documentElement.lang = useLang.getState().lang;

/** Non-hook translate using the current language (for event handlers outside React render). */
export const tr: TFn = (key, vars) => translate(useLang.getState().lang, key, vars);

export function useT(): TFn {
  const lang = useLang((s) => s.lang);
  return (key, vars) => translate(lang, key, vars);
}
