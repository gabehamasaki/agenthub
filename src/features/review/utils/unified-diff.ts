export interface DiffRow {
  type: "context" | "added" | "removed";
  text: string;
  /** `null` where the line does not exist on that side. */
  oldNumber: number | null;
  newNumber: number | null;
}

export interface Hunk {
  /** The `@@ -a,b +c,d @@` line, with what follows it, such as the name of a function. */
  header: string;
  rows: DiffRow[];
}

export type ParsedDiff = { kind: "text"; hunks: Hunk[] } | { kind: "binary" } | { kind: "empty" };

const HUNK_HEADER = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/;

/** Reads what `git diff` prints for one file. */
export function parseUnifiedDiff(text: string): ParsedDiff {
  if (text.trim() === "") return { kind: "empty" };
  const hunks: Hunk[] = [];
  let hunk: Hunk | null = null;
  let oldNumber = 0;
  let newNumber = 0;
  for (const line of text.split("\n")) {
    const start = HUNK_HEADER.exec(line);
    if (start) {
      hunk = { header: line, rows: [] };
      hunks.push(hunk);
      oldNumber = Number(start[1]);
      newNumber = Number(start[2]);
      continue;
    }
    if (!hunk) {
      if (line.startsWith("Binary files ") || line === "GIT binary patch") return { kind: "binary" };
      continue;
    }
    const mark = line[0];
    const content = line.slice(1);
    if (mark === "+") hunk.rows.push({ type: "added", text: content, oldNumber: null, newNumber: newNumber++ });
    else if (mark === "-") hunk.rows.push({ type: "removed", text: content, oldNumber: oldNumber++, newNumber: null });
    else if (mark === " ") hunk.rows.push({ type: "context", text: content, oldNumber: oldNumber++, newNumber: newNumber++ });
    // "\ No newline at end of file" and the empty end of the text carry no line.
  }
  return hunks.length === 0 ? { kind: "empty" } : { kind: "text", hunks };
}
