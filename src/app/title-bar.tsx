import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";

const MINIMIZE = "M2 8h8v2H2z";
const MAXIMIZE = "M2 2h8v8H2zM4 4v4h4V4z";
const RESTORE = "M4 1h7v7h-2V3H4zM1 4h7v7H1zM3 6v3h3V6z";
const CLOSE = "M2 2h2v2H2zM8 2h2v2H8zM4 4h2v2H4zM6 4h2v2H6zM4 6h2v2H4zM6 6h2v2H6zM2 8h2v2H2zM8 8h2v2H8z";

function ControlIcon({ path }: { path: string }) {
  return (
    <svg viewBox="0 0 12 12" width="12" height="12" shapeRendering="crispEdges" aria-hidden="true">
      <path d={path} fill="currentColor" fillRule="evenodd" />
    </svg>
  );
}

export function TitleBar() {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    const appWindow = getCurrentWindow();
    const sync = () => void appWindow.isMaximized().then(setIsMaximized);
    sync();
    const unlisten = appWindow.onResized(sync);
    return () => void unlisten.then((stop) => stop());
  }, []);

  const appWindow = getCurrentWindow();
  const toggleLabel = isMaximized ? "Restaurar" : "Maximizar";

  return (
    <div className="title-bar">
      {/* Dragging and double-click to maximize are handled by the drag region. */}
      <div className="title-bar-name" data-tauri-drag-region>
        AgentHub
      </div>
      <button type="button" className="window-control" aria-label="Minimizar" title="Minimizar" onClick={() => void appWindow.minimize()}>
        <ControlIcon path={MINIMIZE} />
      </button>
      <button type="button" className="window-control" aria-label={toggleLabel} title={toggleLabel} onClick={() => void appWindow.toggleMaximize()}>
        <ControlIcon path={isMaximized ? RESTORE : MAXIMIZE} />
      </button>
      <button type="button" className="window-control window-control-close" aria-label="Fechar" title="Fechar" onClick={() => void appWindow.close()}>
        <ControlIcon path={CLOSE} />
      </button>
    </div>
  );
}
