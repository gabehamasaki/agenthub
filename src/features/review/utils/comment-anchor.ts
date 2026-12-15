import type { ReviewComment } from "../api/review.ts";
import type { DiffRow, Hunk } from "./unified-diff.ts";

export type Side = ReviewComment["side"];

/** The side a row can be commented on: a removed line only exists before, any other one exists now. */
export function sideOf(row: DiffRow): Side {
  return row.type === "removed" ? "old" : "new";
}

export function numberOf(row: DiffRow): number {
  return (sideOf(row) === "old" ? row.oldNumber : row.newNumber) as number;
}

export function rowsOf(hunks: Hunk[]): DiffRow[] {
  return hunks.flatMap((hunk) => hunk.rows);
}

/** The text of the lines `first..last` of one side, or null when the diff does not show all of them. */
export function quoteLines(rows: DiffRow[], side: Side, first: number, last: number): string | null {
  const lines: string[] = [];
  for (let line = first; line <= last; line++) {
    const row = rows.find((candidate) => sideOf(candidate) === side && numberOf(candidate) === line);
    if (!row) return null;
    lines.push(row.text);
  }
  return lines.join("\n");
}

/** A comment is outdated when the lines it was written on are not in the diff anymore, or are other text. */
export function isOutdated(comment: ReviewComment, rows: DiffRow[]): boolean {
  return quoteLines(rows, comment.side, comment.firstLine, comment.lastLine) !== comment.quoted;
}
