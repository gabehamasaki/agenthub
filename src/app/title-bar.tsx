import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";

import { useLiveAgents } from "../features/agents/api/live-agents";
import { useCancelAllTasks } from "../features/conversation/api/conversation";
import { OPEN_PALETTE_EVENT } from "../features/board/utils/palette";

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

/** Asks twice, since stopping cancels the work of every project. */
function StopAllButton() {
  const { data: working = [] } = useLiveAgents();
  const cancelAll = useCancelAllTasks();
  const [isConfirming, setIsConfirming] = useState(false);

  useEffect(() => {
    if (!isConfirming) return;
    const timer = window.setTimeout(() => setIsConfirming(false), 4000);
    return () => window.clearTimeout(timer);
  }, [isConfirming]);

  const stop = () => {
    if (!isConfirming) return setIsConfirming(true);
    setIsConfirming(false);
    cancelAll.mutate();
  };

  return (
    <button
      type="button"
      className={`stop-all${isConfirming ? " stop-all-confirming" : ""}`}
      disabled={working.length === 0 || cancelAll.isPending}
      title="Parar todos os agentes, em todos os projetos"
      onClick={stop}
    >
      {isConfirming ? "Confirmar: parar tudo?" : "Parar tudo"}
    </button>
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
        <img className="title-bar-logo" src="/logo.png" alt="" width="20" height="20" />
        AgentHub
      </div>
      <button
        type="button"
        className="title-search"
        title="Ir para uma tela, falar com um agente ou rodar um playbook"
        onClick={() => window.dispatchEvent(new Event(OPEN_PALETTE_EVENT))}
      >
        Buscar comandos <kbd>Ctrl K</kbd>
      </button>
      <StopAllButton />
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
