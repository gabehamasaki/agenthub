import { useState } from "react";
import { type Memory, memoryKey, useMemoryBudget, useSaveMemoryBudget } from "../api/project-knowledge";
import { healthOf } from "../utils/health";

interface ContextHealthProps {
  projectId: string;
  memories: Memory[];
  onOpen: (key: string) => void;
}

/** How much the notes really reach the agents, which ones went out of date, and what they may take. */
export function ContextHealth({ projectId, memories, onOpen }: ContextHealthProps) {
  const health = healthOf(memories);
  const budget = useMemoryBudget(projectId);
  const saveBudget = useSaveMemoryBudget(projectId);
  const [draft, setDraft] = useState<string | null>(null);
  const shown = draft ?? String(budget.data ?? "");

  return (
    <section className="prompt-group context-health">
      <h3>Saúde do contexto</h3>
      <p className="hint">
        {health.injected} {health.injected === 1 ? "nota entregue" : "notas entregues"} pelo app ao começar tarefas e{" "}
        {health.consulted} {health.consulted === 1 ? "consulta" : "consultas"} feitas pelos próprios agentes.{" "}
        {health.pushed} de {memories.length} {memories.length === 1 ? "nota é entregue" : "notas são entregues"} sozinhas.
      </p>
      {health.stale.length > 0 && (
        <>
          <p className="hint">Obsoletas (os arquivos mudaram ou venceram): reescreva ou apague.</p>
          <ul>
            {health.stale.map((memory) => (
              <li key={memoryKey(memory)}>
                <button type="button" onClick={() => onOpen(memoryKey(memory))}>
                  <strong>{memory.title}</strong>
                  <small>{memory.scopePaths.join(", ") || "vencida"}</small>
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
      <form
        onSubmit={(event) => {
          event.preventDefault();
          const bytes = Number(shown);
          if (Number.isFinite(bytes)) saveBudget.mutate(bytes, { onSuccess: () => setDraft(null) });
        }}
      >
        <label>
          <span>Limite por tarefa (bytes)</span>
          <input type="number" min={200} max={16000} step={100} value={shown} onChange={(event) => setDraft(event.target.value)} />
        </label>
        <button type="submit" className="button" disabled={draft === null || saveBudget.isPending}>
          Salvar limite
        </button>
        {saveBudget.error && <p className="error">{saveBudget.error.message}</p>}
      </form>
    </section>
  );
}
