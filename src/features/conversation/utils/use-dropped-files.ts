import { getCurrentWebview } from "@tauri-apps/api/webview";
import { type RefObject, useEffect, useRef } from "react";

/** Calls `onDrop` with the paths of files dropped on the conversation that holds `target`. */
export function useDroppedFiles(target: RefObject<HTMLElement | null>, onDrop: (paths: string[]) => void) {
  const latest = useRef(onDrop);
  useEffect(() => {
    latest.current = onDrop;
  });

  useEffect(() => {
    // The window gets the drop, not the page: it says where in pixels of the screen.
    const listening = getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type !== "drop") return;
      const area = target.current?.closest(".conversation")?.getBoundingClientRect();
      const x = payload.position.x / window.devicePixelRatio;
      const y = payload.position.y / window.devicePixelRatio;
      if (!area || x < area.left || x > area.right || y < area.top || y > area.bottom) return;
      latest.current(payload.paths);
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [target]);
}
