import { useState } from "react";

export type Theme = "light" | "dark";

const STORAGE_KEY = "theme";

/** The user's choice or, until there is one, the system's. */
function readTheme(): Theme {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (saved === "light" || saved === "dark") return saved;
  return matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function showTheme(theme: Theme) {
  document.documentElement.dataset.theme = theme;
}

/** Called before the first render, so that the app never flashes in the other theme. */
export function startTheme() {
  showTheme(readTheme());
}

export function useTheme() {
  const [theme, setTheme] = useState(readTheme);

  function choose(next: Theme) {
    localStorage.setItem(STORAGE_KEY, next);
    showTheme(next);
    setTheme(next);
  }

  return [theme, choose] as const;
}
