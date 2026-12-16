import type { Dependency, WorkItem } from "../types/work-item.ts";

/** The cards that `item` still waits for: its dependencies that are not done. */
export function blockersOf(item: WorkItem, dependencies: Dependency[], items: WorkItem[]): WorkItem[] {
  return dependencies
    .filter(({ itemId }) => itemId === item.id)
    .map(({ dependsOnId }) => items.find(({ id }) => id === dependsOnId))
    .filter((blocker): blocker is WorkItem => blocker !== undefined && blocker.status !== "done");
}
