import type { Memory } from "../api/project-knowledge";

export interface ContextHealth {
  /** Times the app handed a note to an agent that started a task. */
  injected: number;
  /** Times an agent asked for a note itself. */
  consulted: number;
  /** Notes that are no longer handed over because their files changed or they expired. */
  stale: Memory[];
  /** Notes that nobody read, by the app or by an agent. */
  neverRead: number;
  /** Notes that are handed over by themselves: they have a scope or are always pushed. */
  pushed: number;
}

/** The real use of the notes: what reaches the agents on its own against what they look for. */
export function healthOf(memories: Memory[]): ContextHealth {
  return {
    injected: memories.reduce((total, memory) => total + memory.injectedCount, 0),
    consulted: memories.reduce((total, memory) => total + Math.max(0, memory.recallCount - memory.injectedCount), 0),
    stale: memories.filter((memory) => memory.stale),
    neverRead: memories.filter((memory) => memory.recallCount === 0).length,
    pushed: memories.filter((memory) => memory.alwaysInject || memory.scopePaths.length > 0).length,
  };
}
