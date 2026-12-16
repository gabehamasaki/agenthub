import type { Playbook } from "../types/work-item.ts";

/** Anything can ask the app's command palette to open without knowing where it lives. */
export const OPEN_PALETTE_EVENT = "agenthub:open-command-palette";

/** What the palette offers: a screen to go to, or a playbook to run. */
export type PaletteCommand =
  | { kind: "page"; id: string; title: string; hint: string }
  | { kind: "agent"; id: string; title: string; hint: string }
  | { kind: "playbook"; id: string; title: string; hint: string; playbook: Playbook };

export function agentCommands(agents: { id: string; name: string; roleTitle: string }[]): PaletteCommand[] {
  return agents.map(({ id, name, roleTitle }) => ({
    kind: "agent",
    id,
    title: `Conversar com ${name}`,
    hint: roleTitle,
  }));
}

export function playbookCommands(playbooks: Playbook[]): PaletteCommand[] {
  return playbooks.map((playbook) => ({
    kind: "playbook",
    id: `/${playbook.id}`,
    title: playbook.title,
    hint: `${playbook.steps} cards`,
    playbook,
  }));
}

/** The commands that match what was typed. A leading `/` narrows it to the playbooks. */
export function matchCommands(commands: PaletteCommand[], query: string): PaletteCommand[] {
  const text = query.trim().toLowerCase();
  if (text.startsWith("/")) return commands.filter(({ id }) => id.toLowerCase().includes(text));
  return commands.filter(({ id, title }) => id.toLowerCase().includes(text) || title.toLowerCase().includes(text));
}
