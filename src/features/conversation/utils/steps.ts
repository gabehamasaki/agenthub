import type { ToolKind } from "../../../types/tool-kind.ts";
import type { Entry } from "../types/conversation.ts";

export type ToolEntry = Extract<Entry, { kind: "tool" }>;
export type Block =
  | { kind: "steps"; id: string; tools: ToolEntry[] }
  | { kind: "entry"; id: string; entry: Exclude<Entry, ToolEntry> };

const DESCRIPTIONS: Record<ToolKind, (count: number) => string> = {
  read: (count) => `leu ${count} ${count === 1 ? "arquivo" : "arquivos"}`,
  edit: (count) => `editou ${count} ${count === 1 ? "arquivo" : "arquivos"}`,
  delete: (count) => `apagou ${count} ${count === 1 ? "arquivo" : "arquivos"}`,
  move: (count) => `moveu ${count} ${count === 1 ? "arquivo" : "arquivos"}`,
  search: (count) => `fez ${count} ${count === 1 ? "busca" : "buscas"}`,
  execute: (count) => `rodou ${count} ${count === 1 ? "comando" : "comandos"}`,
  fetch: (count) => `consultou ${count} ${count === 1 ? "página" : "páginas"}`,
  other: (count) => `fez ${count} ${count === 1 ? "outra ação" : "outras ações"}`,
};

/** Puts together the tools used between one message and the next. */
export function groupSteps(entries: Entry[]): Block[] {
  const blocks: Block[] = [];
  for (const entry of entries) {
    const last = blocks.at(-1);
    if (entry.kind !== "tool") blocks.push({ kind: "entry", id: entry.id, entry });
    else if (last?.kind === "steps") last.tools.push(entry);
    else blocks.push({ kind: "steps", id: entry.id, tools: [entry] });
  }
  return blocks;
}

/** Counts each file once, however many times it was read or edited. */
export function describeSteps(tools: ToolEntry[]): string {
  const done = tools.filter(({ status }) => status === "completed");
  const failures = tools.length - done.length;
  const parts = [...new Set(done.map(({ toolKind }) => toolKind))].map((kind) => {
    const titles = done.filter(({ toolKind }) => toolKind === kind).map(({ title }) => title);
    const touchesFiles = kind === "read" || kind === "edit";
    return DESCRIPTIONS[kind](touchesFiles ? new Set(titles).size : titles.length);
  });
  if (failures > 0) parts.push(failures === 1 ? "1 ação falhou" : `${failures} ações falharam`);
  const sentence = new Intl.ListFormat("pt-BR").format(parts);
  return sentence.charAt(0).toUpperCase() + sentence.slice(1);
}
