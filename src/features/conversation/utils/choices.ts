export interface Choice {
  label: string;
  isRecommended: boolean;
}

/** A question the agent ends with, as the prompts ask: a ```opcoes block, one answer per line. */
const CHOICES_BLOCK = /\n*```(?:opcoes|opções)[^\S\n]*\n([\s\S]*?)\n?```\s*$/;
const RECOMMENDED = /\s*\((?:recomendad[oa])\)\s*$/i;

export function splitChoices(text: string): { text: string; choices: Choice[] } {
  const match = CHOICES_BLOCK.exec(text);
  if (!match) return { text, choices: [] };
  const choices = match[1]
    .split("\n")
    .map((line) => line.replace(/^\s*(?:[-*]|\d+[.)])\s*/, "").trim())
    .filter((line) => line !== "")
    .map((line) => ({ label: line.replace(RECOMMENDED, ""), isRecommended: RECOMMENDED.test(line) }));
  return { text: text.slice(0, match.index), choices };
}
