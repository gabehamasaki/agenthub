import type { Playbook } from "../types/work-item.ts";

/** The playbooks that match what was typed, which may start with the `/` of the command. */
export function matchPlaybooks(playbooks: Playbook[], query: string): Playbook[] {
  const text = query.trim().replace(/^\//, "").toLowerCase();
  return playbooks.filter(({ id, title }) => id.includes(text) || title.toLowerCase().includes(text));
}
