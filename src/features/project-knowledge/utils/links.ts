import type { Memory } from "../api/project-knowledge";
import { memoryKey } from "./memory-key.ts";

const isSame = (a: Memory, b: Memory) => a.ownerId === b.ownerId && a.title === b.title;

/**
 * The note that `[[title]]` points to when it is written in a note of `from`: the agent's own
 * note first, then the project's. A project note only reaches project notes.
 */
export function resolveLink(memories: Memory[], from: Memory, title: string): Memory | undefined {
  const named = (ownerId: string | null) =>
    memories.find((memory) => memory.ownerId === ownerId && memory.title.toLowerCase() === title.toLowerCase());
  return (from.ownerId === null ? undefined : named(from.ownerId)) ?? named(null);
}

/** The notes whose links lead to `target`. */
export function citedBy(memories: Memory[], target: Memory): Memory[] {
  return memories.filter(
    (note) =>
      !isSame(note, target) &&
      note.links.some((title) => {
        const found = resolveLink(memories, note, title);
        return found !== undefined && isSame(found, target);
      }),
  );
}

/** Every link that leads to a note, as the keys of where it starts and where it ends. */
export function linkEdges(memories: Memory[]): [string, string][] {
  return memories.flatMap((note) =>
    note.links.flatMap((title): [string, string][] => {
      const found = resolveLink(memories, note, title);
      return found === undefined || isSame(found, note) ? [] : [[memoryKey(note), memoryKey(found)]];
    }),
  );
}
