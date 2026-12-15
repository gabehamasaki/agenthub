import type { Entry } from "../types/conversation.ts";
import { type Choice, splitChoices } from "../../../utils/choices.ts";

/** What the agent said last in a finished task, with the ways forward it offered. */
export function finishMessage(entries: Entry[]): { text: string; choices: Choice[] } {
  const last = entries.findLast((entry) => entry.kind === "text");
  return last?.kind === "text" ? splitChoices(last.text) : { text: "", choices: [] };
}
