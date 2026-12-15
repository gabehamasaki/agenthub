import type { Person, WorkItem } from "../types/work-item";
import { buildDelegations } from "../utils/hierarchy";
import { Assignee } from "./assignee";
import { KIND_LABELS, STATUS_LABELS } from "./work-item-dialog";

interface DelegationFlowProps {
  items: WorkItem[];
  people: Person[];
}

/** How the work flows down the org chart: who handed which open cards to whom. */
export function DelegationFlow({ items, people }: DelegationFlowProps) {
  const lines = buildDelegations(items);
  const personOf = (id: string | null) => people.find((person) => person.id === id);

  return (
    <section className="window delegation-flow" aria-label="Fluxo de trabalho">
      <h2 className="window-title">Fluxo de trabalho</h2>
      {lines.length === 0 && <p className="board-empty">Nenhum trabalho em aberto no quadro.</p>}
      <ul>
        {lines.map(({ reporterId, assigneeId, open, doneCount }) => (
          <li key={`${reporterId}>${assigneeId}`} className="flow-line">
            <Assignee person={personOf(reporterId)} fallback="Você" />
            <span className="flow-arrow" aria-label="delegou para">
              →
            </span>
            <Assignee person={personOf(assigneeId)} />
            <ul className="flow-cards">
              {open.map((item) => (
                <li key={item.id} className="tree-status" data-status={item.status}>
                  {KIND_LABELS[item.kind]} #{item.number} {item.title} · {STATUS_LABELS[item.status]}
                </li>
              ))}
              {doneCount > 0 && <li className="flow-done">+{doneCount} concluídos</li>}
            </ul>
          </li>
        ))}
      </ul>
    </section>
  );
}
