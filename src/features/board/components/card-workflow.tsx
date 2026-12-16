import { Button } from "hamasakis-ui/button";
import { Field } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Select } from "hamasakis-ui/select";
import {
  useCardWorkflow,
  useChangeDependency,
  useDependencies,
  useRunActions,
  useSetAutonomy,
} from "../api/work-items";
import type { Autonomy, Person, WorkItem } from "../types/work-item";
import { AUTONOMY_LABELS } from "./dag-proposal-panel";

const NONE = "none";

const RUN_LABELS: Record<string, string> = {
  queued: "Na fila",
  planning: "Planejando",
  awaiting_plan_approval: "Esperando aprovar o plano",
  provisioning_workspace: "Preparando a cópia de trabalho",
  running: "Trabalhando",
  awaiting_peer_approval: "Esperando aprovar a ajuda de um colega",
  waiting_for_peer: "Esperando um colega",
  paused_by_human: "Pausado",
  verifying: "Rodando os gates",
  awaiting_review: "Esperando a sua revisão",
  merge_queued: "Na fila de merge",
  conflict: "Conflito no merge",
  completed: "Concluído",
  failed: "Falhou",
  cancelled: "Cancelado",
};

interface CardWorkflowSectionProps {
  projectId: string;
  item: WorkItem;
  items: WorkItem[];
  people: Person[];
}

/** How the card is worked on: autonomy, what it waits for and the runs it had. */
export function CardWorkflowSection({ projectId, item, items, people }: CardWorkflowSectionProps) {
  const workflow = useCardWorkflow(item.id);
  const setAutonomy = useSetAutonomy(item.id);
  const dependencies = useDependencies(projectId);
  const changeDependency = useChangeDependency(projectId);
  const { approve, reopen } = useRunActions(projectId, item.id);
  const runs = workflow.data?.runs ?? [];
  const waitsFor = (dependencies.data ?? [])
    .filter(({ itemId }) => itemId === item.id)
    .map(({ dependsOnId }) => items.find(({ id }) => id === dependsOnId))
    .filter((card): card is WorkItem => card !== undefined);
  const candidates = items.filter(
    (card) => card.id !== item.id && !waitsFor.some(({ id }) => id === card.id),
  );
  const error = [setAutonomy, changeDependency, approve, reopen].find((action) => action.error)?.error;

  return (
    <section className="card-workflow" aria-label="Fluxo do card">
      <h3>Fluxo</h3>
      {workflow.error && <Notice variant="error">{workflow.error.message}</Notice>}
      <Field label="Autonomia" hint="Até onde o agente vai sozinho neste card.">
        <Select
          value={workflow.data?.autonomy ?? "ask"}
          onValueChange={(mode) => setAutonomy.mutate(mode as Autonomy)}
          options={Object.entries(AUTONOMY_LABELS).map(([value, label]) => ({ value, label }))}
        />
      </Field>
      <div className="field">
        Espera por
        {waitsFor.length === 0 && <p className="board-empty">Nada: pode começar já.</p>}
        <ul className="workflow-list">
          {waitsFor.map((card) => (
            <li key={card.id}>
              <span>
                #{card.number} {card.title}
              </span>
              <Button
                type="button"
                onClick={() => changeDependency.mutate({ itemId: item.id, dependsOnId: card.id, add: false })}
              >
                Tirar
              </Button>
            </li>
          ))}
        </ul>
        {candidates.length > 0 && (
          <Select
            value={NONE}
            onValueChange={(dependsOnId) =>
              dependsOnId !== NONE && changeDependency.mutate({ itemId: item.id, dependsOnId, add: true })
            }
            options={[
              { value: NONE, label: "Esperar por outro card…" },
              ...candidates.map((card) => ({ value: card.id, label: `#${card.number} ${card.title}` })),
            ]}
          />
        )}
      </div>
      {runs.length > 0 && (
        <div className="field">
          Execuções
          <ul className="workflow-list">
            {runs.map((run) => (
              <li key={run.id}>
                <span>
                  {RUN_LABELS[run.status] ?? run.status}
                  <small>
                    {" · "}
                    {people.find(({ id }) => id === run.agentId)?.name ?? "alguém que saiu do time"}
                    {run.branchName && ` · ${run.branchName}`}
                    {run.fixAttempts > 0 && ` · ${run.fixAttempts} ${run.fixAttempts === 1 ? "correção" : "correções"}`}
                  </small>
                </span>
                {run.status === "awaiting_review" && (
                  <Button type="button" variant="primary" onClick={() => approve.mutate(run.id)}>
                    Aprovar merge
                  </Button>
                )}
                {(run.status === "failed" || run.status === "conflict") && (
                  <>
                    <Button type="button" onClick={() => reopen.mutate({ runId: run.id, freshWorktree: false })}>
                      Reabrir
                    </Button>
                    <Button type="button" onClick={() => reopen.mutate({ runId: run.id, freshWorktree: true })}>
                      Do zero
                    </Button>
                  </>
                )}
              </li>
            ))}
          </ul>
        </div>
      )}
      {error && <Notice variant="error">{error.message}</Notice>}
    </section>
  );
}
