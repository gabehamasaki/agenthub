import type { Memory } from "../api/project-knowledge";

/** Titles repeat: the project and each agent may have a note with the same one. */
export function memoryKey({ ownerId, title }: Pick<Memory, "ownerId" | "title">): string {
  return `${ownerId ?? "project"}|${title}`;
}
