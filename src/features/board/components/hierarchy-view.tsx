import { useState } from "react";
import type { Person, WorkItem } from "../types/work-item";
import { buildHierarchy } from "../utils/hierarchy";
import { Assignee } from "./assignee";
import { KIND_LABELS, STATUS_LABELS } from "./work-item-dialog";

interface HierarchyViewProps {
  items: WorkItem[];
  people: Person[];
  onOpen: (itemId: string) => void;
}

export function HierarchyView({ items, people, onOpen }: HierarchyViewProps) {
  const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(new Set());
  const groups = buildHierarchy(items);
  const personOf = (item: WorkItem) => people.find(({ id }) => id === item.assigneeId);

  const toggle = (key: string) => {
    const next = new Set(collapsed);
    if (!next.delete(key)) next.add(key);
    setCollapsed(next);
  };

  const row = (item: WorkItem) => (
    <button type="button" className="tree-row" data-kind={item.kind} onClick={() => onOpen(item.id)}>
      <span className="work-kind">
        {KIND_LABELS[item.kind]} #{item.number}
      </span>
      <strong>{item.title}</strong>
      <span className="tree-status" data-status={item.status}>
        {STATUS_LABELS[item.status]}
      </span>
      <Assignee person={personOf(item)} />
    </button>
  );

  return (
    <div className="tree">
      {groups.map(({ epic, children }) => {
        const key = epic?.id ?? "loose";
        const isCollapsed = collapsed.has(key);
        const done = children.filter(({ item }) => item.status === "done").length;
        return (
          <section key={key} className="window tree-group">
            <div className="tree-head">
              <button
                type="button"
                className="tree-toggle"
                aria-expanded={!isCollapsed}
                aria-label={isCollapsed ? "Expandir" : "Recolher"}
                onClick={() => toggle(key)}
              >
                {isCollapsed ? "▸" : "▾"}
              </button>
              {epic ? row(epic) : <strong className="tree-loose">Sem épico</strong>}
              <small>
                {done}/{children.length} concluídos
              </small>
            </div>
            {!isCollapsed && (
              <ul className="tree-children">
                {children.map(({ item, subtasks }) => (
                  <li key={item.id}>
                    {row(item)}
                    {subtasks.length > 0 && (
                      <ul className="tree-subtasks">
                        {subtasks.map((subtask) => (
                          <li key={subtask.id}>{row(subtask)}</li>
                        ))}
                      </ul>
                    )}
                  </li>
                ))}
                {children.length === 0 && <li className="board-empty">Nenhum card neste épico ainda.</li>}
              </ul>
            )}
          </section>
        );
      })}
    </div>
  );
}
