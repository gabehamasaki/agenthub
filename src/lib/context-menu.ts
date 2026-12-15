import { useSyncExternalStore } from "react";

export interface MenuItem {
  label: string;
  onSelect: () => void;
}

export interface OpenMenu {
  x: number;
  y: number;
  items: MenuItem[];
}

let current: OpenMenu | null = null;
const listeners = new Set<() => void>();

function set(next: OpenMenu | null) {
  current = next;
  for (const listener of listeners) listener();
}

export function closeContextMenu() {
  if (current) set(null);
}

/** Opens our menu in place of the browser's. Handlers nearer the target win over the app-wide one. */
export function showContextMenu(event: { clientX: number; clientY: number; preventDefault: () => void; stopPropagation: () => void }, items: MenuItem[]) {
  event.preventDefault();
  event.stopPropagation();
  set(items.length === 0 ? null : { x: event.clientX, y: event.clientY, items });
}

export function useOpenMenu() {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => current,
  );
}
