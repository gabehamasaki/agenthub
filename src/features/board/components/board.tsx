import type { CSSProperties } from "react";
import { useState } from "react";
import { useWorkItems } from "../api/work-items";
import type { Person, WorkItem, WorkItemKind, WorkItemStatus } from "../types/work-item";
import { epicOf, subtaskProgress } from "../utils/hierarchy";
import { Assignee } from "./assignee";
import { HierarchyView } from "./hierarchy-view";
import { KIND_LABELS, WorkItemDialog } from "./work-item-dialog";

const COLUMNS: { status: WorkItemStatus; label: string }[] = [
  { status: "todo", label: "A fazer" },
  { status: "inProgress", label: "Em andamento" },
  { status: "testing", label: "Em teste" },
  { status: "readyToDeploy", label: "Pronto p/ deploy" },
  { status: "done", label: "Concluído" },
];

/** A steady color for each epic, so its cards read as a group at a glance. */
export function epicStyle(epic: WorkItem): CSSProperties {
  return { "--epic-hue": (epic.number * 67) % 360 } as CSSProperties;
}

const NOBODY = "nobody";

interface BoardProps {
  projectId: string;
  people: Person[];
}

/** `null` while no dialog is open; `"new"` for a new card. */
type Opened = string | "new" | null;

export function Board({ projectId, people }: BoardProps) {
  const items = useWorkItems(projectId);
  const [kind, setKind] = useState<WorkItemKind | "">("");
  const [assignee, setAssignee] = useState("");
  const [view, setView] = useState<"columns" | "hierarchy">("columns");
  const [opened, setOpened] = useState<Opened>(null);
  const all = items.data ?? [];
  const shown = all.filter(
    (item) =>
      item.kind !== "subtask" &&
      (!kind || item.kind === kind) &&
      (!assignee || (item.assigneeId ?? NOBODY) === assignee),
  );
  const openedItem = all.find(({ id }) => id === opened) ?? null;

  return (
    <main className="board">
      <div className="board-bar">
        {view === "columns" && (
          <>
          <label className="field">
            Tipo
            <select value={kind} onChange={(event) => setKind(event.target.value as WorkItemKind | "")}>
              <option value="">Todos</option>
              {Object.entries(KIND_LABELS).map(([value, label]) => (
                <option key={value} value={value}>
                  {label}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            Responsável
            <select value={assignee} onChange={(event) => setAssignee(event.target.value)}>
              <option value="">Todos</option>
              <option value={NOBODY}>Ninguém</option>
              {people.map(({ id, name }) => (
                <option key={id} value={id}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          </>
        )}
        <div className="view-switch" role="group" aria-label="Visualização">
          <button type="button" aria-pressed={view === "columns"} onClick={() => setView("columns")}>
            Colunas
          </button>
          <button type="button" aria-pressed={view === "hierarchy"} onClick={() => setView("hierarchy")}>
            Hierarquia
          </button>
        </div>
        <button type="button" className="button primary" onClick={() => setOpened("new")}>
          Novo card
        </button>
      </div>
      {items.error && <p className="error">{items.error.message}</p>}
      {items.data?.length === 0 && (
        <p className="board-empty">
          Nenhum card ainda. Crie o primeiro ou peça ao CEO para planejar o trabalho no quadro.
        </p>
      )}
      {view === "hierarchy" && <HierarchyView items={all} people={people} onOpen={setOpened} />}
      {view === "columns" && (
        <div className="board-columns">
          {COLUMNS.map(({ status, label }) => {
            const cards = shown.filter((item) => item.status === status);
            return (
              <section key={status} className="window board-column" aria-label={label}>
                <h2 className="window-title">
                  {label} <small>{cards.length}</small>
                </h2>
                <ul>
                  {cards.map((item) => (
                    <li key={item.id}>
                      <Card item={item} items={all} people={people} onOpen={() => setOpened(item.id)} />
                    </li>
                  ))}
                </ul>
              </section>
            );
          })}
        </div>
      )}
      {opened && (
        <WorkItemDialog
          key={opened}
          projectId={projectId}
          item={openedItem}
          items={all}
          people={people}
          onOpen={setOpened}
          onClose={() => setOpened(null)}
        />
      )}
    </main>
  );
}

interface CardProps {
  item: WorkItem;
  items: WorkItem[];
  people: Person[];
  onOpen: () => void;
}

const KIND_ICONS: Record<WorkItemKind, string> = {
  epic: "⚑",
  story: "❏",
  task: "✓",
  subtask: "↳",
  bug: "!",
};

function Card({ item, items, people, onOpen }: CardProps) {
  const epic = epicOf(item, items);
  const parent = items.find(({ id }) => id === item.parentId);
  const assignee = people.find(({ id }) => id === item.assigneeId);
  const { subtasks, done, total } = subtaskProgress(item, items);
  return (
    <button type="button" className="work-card" data-kind={item.kind} onClick={onOpen}>
      <span className="work-head">
        <span className="kind-icon" data-kind={item.kind} aria-hidden="true">
          {KIND_ICONS[item.kind]}
        </span>
        <span className="work-kind">
          {KIND_LABELS[item.kind]} #{item.number}
        </span>
      </span>
      <strong className="work-title">{item.title}</strong>
      {epic && (
        <span className="epic-chip" style={epicStyle(epic)}>
          {epic.title}
        </span>
      )}
      {parent && parent !== epic && (
        <small>
          em #{parent.number} {parent.title}
        </small>
      )}
      {total > 0 && (
        <span className="subtask-list">
          <span className="subtask-count">
            Subtasks {done}/{total}
          </span>
          <progress value={done} max={total} aria-hidden="true" />
          {subtasks.map((subtask) => (
            <span key={subtask.id} className="subtask-line" data-done={subtask.status === "done"}>
              {subtask.status === "done" ? "✓" : "○"} {subtask.title}
            </span>
          ))}
        </span>
      )}
      <Assignee person={assignee} />
    </button>
  );
}
