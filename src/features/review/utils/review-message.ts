import type { ReviewComment } from "../api/review.ts";

function placeOf(comment: ReviewComment): string {
  const lines =
    comment.firstLine === comment.lastLine ? `linha ${comment.firstLine}` : `linhas ${comment.firstLine}-${comment.lastLine}`;
  return `${comment.path}, ${lines}${comment.side === "old" ? " (antes da mudança)" : ""}`;
}

function quote(text: string): string {
  return text
    .split("\n")
    .map((line) => `> ${line}`)
    .join("\n");
}

/** The task that carries the open comments of a review to the agent that will act on them. */
export function reviewMessage(comments: ReviewComment[]): string {
  const open = comments.filter((comment) => !comment.isResolved);
  const items = open.map((comment) => `### ${placeOf(comment)}\n${quote(comment.quoted)}\n\n${comment.body.trim()}`);
  return [
    "Revisei as mudanças do projeto e deixei comentários nas linhas abaixo.",
    "Faça o que cada um pede. Se for uma pergunta, só responda, sem mexer no código.",
    "",
    items.join("\n\n"),
  ].join("\n");
}
