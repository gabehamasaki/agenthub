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
