import type { WorkItem, WorkItemKind } from "../types/work-item.ts";

/** The same rule as the core: epics group work, and subtasks split a story, task or bug. */
export function parentKindsOf(kind: WorkItemKind): WorkItemKind[] {
  if (kind === "epic") return [];
  if (kind === "subtask") return ["story", "task", "bug"];
  return ["epic"];
}

export function needsParent(kind: WorkItemKind): boolean {
  return kind === "subtask";
}

export function possibleParents(items: WorkItem[], kind: WorkItemKind): WorkItem[] {
  const kinds = parentKindsOf(kind);
  return items.filter((item) => kinds.includes(item.kind));
}

export interface HierarchyNode {
  item: WorkItem;
  subtasks: WorkItem[];
}

export interface HierarchyGroup {
  /** `null` groups the cards that belong to no epic. */
  epic: WorkItem | null;
  children: HierarchyNode[];
}

/** Epics hold stories, tasks and bugs, which hold subtasks. Empty epics stay, to be filled. */
export function buildHierarchy(items: WorkItem[]): HierarchyGroup[] {
  const subtasksOf = (parent: WorkItem) => items.filter((item) => item.parentId === parent.id);
  const nodesOf = (epicId: string | null) =>
    items
      .filter((item) => item.kind !== "epic" && item.kind !== "subtask" && item.parentId === epicId)
      .map((item) => ({ item, subtasks: subtasksOf(item) }));
  const groups = items
    .filter((item) => item.kind === "epic")
    .map((epic) => ({ epic, children: nodesOf(epic.id) }));
  const loose = nodesOf(null);
  return loose.length > 0 ? [...groups, { epic: null, children: loose }] : groups;
}

export interface Delegation {
  /** `null` when the user created the cards. */
  reporterId: string | null;
  assigneeId: string | null;
  open: WorkItem[];
  doneCount: number;
}

/** Who handed work to whom, from the cards: one line for each pair, with what is still open. */
export function buildDelegations(items: WorkItem[]): Delegation[] {
  const lines = new Map<string, Delegation>();
  for (const item of items) {
    if (item.kind === "epic") continue;
    const key = `${item.reporterId}>${item.assigneeId}`;
    const line = lines.get(key) ?? {
      reporterId: item.reporterId,
      assigneeId: item.assigneeId,
      open: [],
      doneCount: 0,
    };
    if (item.status === "done") line.doneCount += 1;
    else line.open.push(item);
    lines.set(key, line);
  }
  return [...lines.values()].filter(({ open }) => open.length > 0);
}

/** The epic a card belongs to, directly or through the card that a subtask splits. */
export function epicOf(item: WorkItem, items: WorkItem[]): WorkItem | null {
  const parent = items.find(({ id }) => id === item.parentId);
  if (!parent) return null;
  return parent.kind === "epic" ? parent : epicOf(parent, items);
}

export interface Progress {
  done: number;
  total: number;
}

/** The subtasks of a card and how many are done. */
export function subtaskProgress(item: WorkItem, items: WorkItem[]): { subtasks: WorkItem[] } & Progress {
  const subtasks = items.filter((other) => other.kind === "subtask" && other.parentId === item.id);
  return { subtasks, done: subtasks.filter(({ status }) => status === "done").length, total: subtasks.length };
}

/** The stories, tasks and bugs of an epic and how many are done. */
export function epicProgress(epic: WorkItem, items: WorkItem[]): Progress {
  const children = items.filter((item) => item.parentId === epic.id);
  return { done: children.filter(({ status }) => status === "done").length, total: children.length };
}
