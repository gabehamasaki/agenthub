export type Trigger = "/" | "@";

/** The word being typed when it asks for a skill (`/`) or a file (`@`). */
export interface Mention {
  trigger: Trigger;
  query: string;
  /** Where the word starts and where the caret is. */
  start: number;
  end: number;
}

export function findMention(text: string, caret: number): Mention | null {
  const start = Math.max(text.lastIndexOf(" ", caret - 1), text.lastIndexOf("\n", caret - 1)) + 1;
  const trigger = text[start];
  if (trigger !== "/" && trigger !== "@") return null;
  return { trigger, query: text.slice(start + 1, caret), start, end: caret };
}

/** Replaces the word with the choice and puts the caret after it. */
export function completeMention(text: string, mention: Mention, value: string) {
  const inserted = `${mention.trigger}${value} `;
  const after = text.slice(mention.end).replace(/^\S*/, "").replace(/^ /, "");
  return {
    text: text.slice(0, mention.start) + inserted + after,
    caret: mention.start + inserted.length,
  };
}
