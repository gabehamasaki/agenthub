import type { FileChange } from "../types/file-change";
import { type DiffLine, diffLines } from "../utils/line-diff";

/** Unchanged lines kept around each change, so that it can be found in the file. */
const CONTEXT = 3;
const MARKS: Record<DiffLine["type"], string> = { same: " ", added: "+", removed: "-" };

type Row = DiffLine | { type: "skipped"; count: number };

/** Hides long runs of unchanged lines, keeping a few beside each change. */
function rowsOf(lines: DiffLine[]): Row[] {
  const isNearChange = (index: number) =>
    lines
      .slice(Math.max(0, index - CONTEXT), index + CONTEXT + 1)
      .some(({ type }) => type !== "same");
  const rows: Row[] = [];
  lines.forEach((line, index) => {
    if (line.type !== "same" || isNearChange(index)) return rows.push(line);
    const last = rows.at(-1);
    if (last?.type === "skipped") last.count++;
    else rows.push({ type: "skipped", count: 1 });
  });
  return rows;
}

export function FileDiff({ change }: { change: FileChange }) {
  const rows = rowsOf(diffLines(change.oldText, change.newText));
  const added = rows.filter(({ type }) => type === "added").length;
  const removed = rows.filter(({ type }) => type === "removed").length;

  return (
    <figure className="file-diff">
      <figcaption>
        {/* The mark keeps the leading slash on the left in a right-to-left box. */}
        <code title={change.path}>{`\u200e${change.path}`}</code>
        <span>
          {change.oldText === null && "novo "}
          <ins>+{added}</ins> <del>-{removed}</del>
        </span>
      </figcaption>
      <pre>
        {rows.map((row, index) =>
          row.type === "skipped" ? (
            <span key={index} className="skipped">
              {row.count === 1 ? "··· 1 linha igual" : `··· ${row.count} linhas iguais`}
            </span>
          ) : (
            <span key={index} data-line={row.type}>
              {MARKS[row.type]} {row.text}
            </span>
          ),
        )}
      </pre>
    </figure>
  );
}
