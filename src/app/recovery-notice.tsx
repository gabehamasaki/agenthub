import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { callCommand } from "../lib/tauri";

/** Tells the user that the tasks left open when the app last closed started again by themselves. */
export function RecoveryNotice() {
  const [isDismissed, setIsDismissed] = useState(false);
  const { data: count = 0 } = useQuery({
    queryKey: ["recovered-task-count"],
    queryFn: () => callCommand<number>("recovered_task_count"),
    staleTime: Infinity,
  });
  if (count === 0 || isDismissed) return null;

  return (
    <aside className="work-alerts recovery-notice" aria-label="Recuperação">
      <section className="notice work-alert" role="status">
        <strong>{count === 1 ? "1 tarefa recuperada" : `${count} tarefas recuperadas`}</strong>
        <p>O AgentHub foi fechado com trabalho em andamento. Os agentes já voltaram de onde pararam.</p>
        <footer className="actions">
          <button type="button" className="button" onClick={() => setIsDismissed(true)}>
            Entendi
          </button>
        </footer>
      </section>
    </aside>
  );
}
