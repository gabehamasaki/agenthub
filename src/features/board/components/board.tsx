import { Button } from "hamasakis-ui/button";
import { Notice } from "hamasakis-ui/notice";
import { Select } from "hamasakis-ui/select";
import { ToggleGroup } from "hamasakis-ui/toggle";
import { Window } from "hamasakis-ui/window";
import type { CSSProperties, ReactNode } from "react";
import { useState } from "react";
import { useDependencies, useWorkItems } from "../api/work-items";
import type { Dependency, Person, WorkItem, WorkItemKind, WorkItemStatus } from "../types/work-item";
import { blockersOf } from "../utils/dependencies";
import { epicOf, epicProgress, subtaskProgress } from "../utils/hierarchy";
import { Assignee } from "./assignee";
import { DagProposalPanel } from "./dag-proposal-panel";
import { HierarchyView } from "./hierarchy-view";
import { KIND_LABELS, WorkItemDialog } from "./work-item-dialog";

type View = "columns" | "backlog" | "epics" | "hierarchy";

const VIEWS: { view: View; label: string }[] = [
  { view: "columns", label: "Quadro" },
  { view: "backlog", label: "Backlog" },
  { view: "epics", label: "Épicos" },
  { view: "hierarchy", label: "Hierarquia" },
];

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
/** Radix Select cannot hold an empty value, so "everyone" has its own. */
const ALL = "all";

interface BoardProps {
  projectId: string;
  people: Person[];
}

/** `null` while no dialog is open; `"new"` for a new card. */
type Opened = string | "new" | null;

export function Board({ projectId, people }: BoardProps) {
  const items = useWorkItems(projectId);
  const dependencies = useDependencies(projectId).data ?? [];
  const [kind, setKind] = useState<WorkItemKind | "">("");
  const [assignee, setAssignee] = useState("");
  const [view, setView] = useState<View>("columns");
  const [opened, setOpened] = useState<Opened>(null);
  const all = items.data ?? [];
  const shown = all.filter(
    (item) =>
      item.kind !== "subtask" &&
      item.kind !== "epic" &&
      (!kind || item.kind === kind) &&
      (!assignee || (item.assigneeId ?? NOBODY) === assignee),
  );
  const openedItem = all.find(({ id }) => id === opened) ?? null;

  return (
    <main className="board">
      <div className="board-bar">
        {(view === "columns" || view === "backlog") && (
          <>
          <label className="field">
            Tipo
            <Select
              className="w-44!"
              value={kind || ALL}
              onValueChange={(value) => setKind(value === ALL ? "" : (value as WorkItemKind))}
              options={[
                { value: ALL, label: "Todos" },
                ...Object.entries(KIND_LABELS).map(([value, label]) => ({ value, label })),
              ]}
            />
          </label>
          <label className="field">
            Responsável
            <Select
              className="w-44!"
              value={assignee || ALL}
              onValueChange={(value) => setAssignee(value === ALL ? "" : value)}
              options={[
                { value: ALL, label: "Todos" },
                { value: NOBODY, label: "Ninguém" },
                ...people.map(({ id, name }) => ({ value: id, label: name })),
              ]}
            />
          </label>
          </>
        )}
        <ToggleGroup
          className="ml-auto"
          options={VIEWS.map(({ view: value, label }) => ({ value, label }))}
          value={view}
          onValueChange={(value) => setView(value as View)}
        />
        <Button variant="primary" onClick={() => setOpened("new")}>
          Novo card
        </Button>
      </div>
      <DagProposalPanel projectId={projectId} people={people} />
      {items.error && <Notice variant="error">{items.error.message}</Notice>}
      {items.data?.length === 0 && (
        <p className="board-empty">
          Nenhum card ainda. Crie o primeiro ou peça ao CEO para planejar o trabalho no quadro.
        </p>
      )}
      {view === "hierarchy" && <HierarchyView items={all} people={people} onOpen={setOpened} />}
      {view === "backlog" && (
        <CardList cards={shown.filter(({ status }) => status === "backlog")} empty="O backlog está vazio.">
          {(item) => <Card item={item} items={all} dependencies={dependencies} people={people} onOpen={() => setOpened(item.id)} />}
        </CardList>
      )}
      {view === "epics" && (
        <CardList cards={all.filter(({ kind }) => kind === "epic")} empty="Nenhum épico ainda.">
          {(item) => <Card item={item} items={all} dependencies={dependencies} people={people} onOpen={() => setOpened(item.id)} />}
        </CardList>
      )}
      {view === "columns" && (
        <div className="board-columns">
          {COLUMNS.map(({ status, label }) => {
            const cards = shown.filter((item) => item.status === status);
            return (
              <Window key={status} title={`${label} · ${cards.length}`} className="board-column" aria-label={label}>
                <ul>
                  {cards.map((item) => (
                    <li key={item.id}>
                      <Card item={item} items={all} dependencies={dependencies} people={people} onOpen={() => setOpened(item.id)} />
                    </li>
                  ))}
                </ul>
              </Window>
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

interface CardListProps {
  cards: WorkItem[];
  empty: string;
  children: (item: WorkItem) => ReactNode;
}

function CardList({ cards, empty, children }: CardListProps) {
  if (cards.length === 0) return <p className="board-empty">{empty}</p>;
  return (
    <ul className="card-list">
      {cards.map((item) => (
        <li key={item.id}>{children(item)}</li>
      ))}
    </ul>
  );
}

interface CardProps {
  item: WorkItem;
  items: WorkItem[];
  dependencies: Dependency[];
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

function Card({ item, items, dependencies, people, onOpen }: CardProps) {
  const epic = epicOf(item, items);
  const parent = items.find(({ id }) => id === item.parentId);
  const assignee = people.find(({ id }) => id === item.assigneeId);
  const nameOf = (id: string | null) => people.find((person) => person.id === id)?.name;
  const creator = item.reporterId ? (nameOf(item.reporterId) ?? "alguém que saiu do time") : "você";
  const { subtasks, done, total } = subtaskProgress(item, items);
  const progress = item.kind === "epic" ? epicProgress(item, items) : null;
  const blockers = blockersOf(item, dependencies, items);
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
      {blockers.length > 0 && (
        <small className="work-blocked">
          Bloqueado por {blockers.map(({ number }) => `#${number}`).join(", ")}
        </small>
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
              <small> · {nameOf(subtask.assigneeId) ?? "sem responsável"}</small>
            </span>
          ))}
        </span>
      )}
      {progress && progress.total > 0 && (
        <span className="epic-progress">
          <span>
            Cards {progress.done}/{progress.total}
          </span>
          <progress value={progress.done} max={progress.total} aria-hidden="true" />
        </span>
      )}
      <small className="work-creator">Criado por {creator}</small>
      <Assignee person={assignee} />
    </button>
  );
}
