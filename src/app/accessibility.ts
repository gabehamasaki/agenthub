import { useState } from "react";

export type Accessibility = {
  highContrast: boolean;
  readableFont: boolean;
  underlineLinks: boolean;
  reduceMotion: boolean;
  fontScale: number;
};

export const FONT_SCALES = [1, 1.15, 1.3] as const;

const STORAGE_KEY = "accessibility";
const DEFAULTS: Accessibility = {
  highContrast: false,
  readableFont: false,
  underlineLinks: false,
  reduceMotion: false,
  fontScale: 1,
};

function readAccessibility(): Accessibility {
  try {
    return { ...DEFAULTS, ...JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}") };
  } catch {
    return DEFAULTS;
  }
}

// Turned off means "no attribute", so the kit keeps following the system's own preference.
function setFlag(name: string, value: string, on: boolean) {
  const root = document.documentElement;
  if (on) root.setAttribute(name, value);
  else root.removeAttribute(name);
}

function showAccessibility(settings: Accessibility) {
  setFlag("data-contrast", "more", settings.highContrast);
  setFlag("data-font", "readable", settings.readableFont);
  setFlag("data-links", "underline", settings.underlineLinks);
  setFlag("data-motion", "reduce", settings.reduceMotion);
  document.documentElement.style.setProperty("--font-scale", String(settings.fontScale));
}

export function startAccessibility() {
  showAccessibility(readAccessibility());
}

export function useAccessibility() {
  const [settings, setSettings] = useState(readAccessibility);

  function change(next: Accessibility) {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    showAccessibility(next);
    setSettings(next);
  }

  return [settings, change] as const;
}
