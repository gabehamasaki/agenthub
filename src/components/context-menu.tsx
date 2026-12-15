import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { closeContextMenu, showContextMenu, useOpenMenu } from "../lib/context-menu";
import { defaultMenuItems } from "../lib/default-menu-items";

/** Replaces the browser's right-click menu everywhere. Mount it once, at the root. */
export function ContextMenu() {
  const menu = useOpenMenu();
  const list = useRef<HTMLUListElement>(null);
  const [position, setPosition] = useState({ left: 0, top: 0 });

  useEffect(() => {
    function onContextMenu(event: MouseEvent) {
      showContextMenu(event, defaultMenuItems(event.target));
    }
    document.addEventListener("contextmenu", onContextMenu);
    return () => document.removeEventListener("contextmenu", onContextMenu);
  }, []);

  useEffect(() => {
    if (!menu) return;
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") closeContextMenu();
    }
    function onPointerDown(event: PointerEvent) {
      if (!list.current?.contains(event.target as Node)) closeContextMenu();
    }
    document.addEventListener("keydown", onKeyDown);
    document.addEventListener("pointerdown", onPointerDown, true);
    window.addEventListener("blur", closeContextMenu);
    window.addEventListener("resize", closeContextMenu);
    window.addEventListener("wheel", closeContextMenu, { passive: true });
    return () => {
      document.removeEventListener("keydown", onKeyDown);
      document.removeEventListener("pointerdown", onPointerDown, true);
      window.removeEventListener("blur", closeContextMenu);
      window.removeEventListener("resize", closeContextMenu);
      window.removeEventListener("wheel", closeContextMenu);
    };
  }, [menu]);

  // The menu is measured once it exists, so that it can be pulled back inside the window.
  useLayoutEffect(() => {
    if (!menu || !list.current) return;
    const { width, height } = list.current.getBoundingClientRect();
    setPosition({
      left: Math.max(0, Math.min(menu.x, window.innerWidth - width)),
      top: Math.max(0, Math.min(menu.y, window.innerHeight - height)),
    });
    list.current.querySelector("button")?.focus();
  }, [menu]);

  if (!menu) return null;
  return (
    <ul ref={list} className="context-menu" role="menu" style={position}>
      {menu.items.map((item) => (
        <li key={item.label} role="none">
          <button
            type="button"
            role="menuitem"
            onClick={() => {
              closeContextMenu();
              item.onSelect();
            }}
          >
            {item.label}
          </button>
        </li>
      ))}
    </ul>
  );
}
