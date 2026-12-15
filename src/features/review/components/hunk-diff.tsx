import { type MouseEvent, useState } from "react";
import { showContextMenu } from "../../../lib/context-menu";
import { type ReviewComment, useAddComment } from "../api/review";
import { isOutdated, numberOf, quoteLines, rowsOf, type Side, sideOf } from "../utils/comment-anchor";
import { type DiffRow, parseUnifiedDiff } from "../utils/unified-diff";
import { CommentForm, CommentThread } from "./line-comments";

const MARKS: Record<DiffRow["type"], string> = { context: " ", added: "+", removed: "-" };

interface Selection {
  side: Side;
  first: number;
  last: number;
}

interface HunkDiffProps {
  projectId: string;
  path: string;
  text: string;
  truncated: boolean;
  comments: ReviewComment[];
}

export function HunkDiff({ projectId, path, text, truncated, comments }: HunkDiffProps) {
  const [selection, setSelection] = useState<Selection | null>(null);
  const [anchor, setAnchor] = useState<number | null>(null);
  const add = useAddComment(projectId);
  const diff = parseUnifiedDiff(text);
  if (diff.kind === "binary") return <p className="review-note">Arquivo binário: não há o que mostrar linha a linha.</p>;
  if (diff.kind === "empty") return <p className="review-note">Sem mudanças de conteúdo neste arquivo.</p>;

  const rows = rowsOf(diff.hunks);
  const lost = comments.filter((comment) => isOutdated(comment, rows));
  const located = comments.filter((comment) => !lost.includes(comment));

  function startDrag(row: DiffRow, event: MouseEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    choose(row, event.shiftKey);
    setAnchor(event.shiftKey && selection?.side === sideOf(row) ? null : numberOf(row));
  }

  function dragOver(row: DiffRow) {
    if (anchor === null || selection?.side !== sideOf(row)) return;
    const line = numberOf(row);
    setSelection({ side: selection.side, first: Math.min(anchor, line), last: Math.max(anchor, line) });
  }

  function choose(row: DiffRow, extend: boolean) {
    const side = sideOf(row);
    const line = numberOf(row);
    if (extend && selection?.side === side) {
      setSelection({ side, first: Math.min(selection.first, line), last: Math.max(selection.last, line) });
      return;
    }
    setSelection({ side, first: line, last: line });
  }

  function save(body: string) {
    if (!selection) return;
    const quoted = quoteLines(rows, selection.side, selection.first, selection.last) ?? "";
    add.mutate(
      { path, side: selection.side, firstLine: selection.first, lastLine: selection.last, quoted, body },
      { onSuccess: () => setSelection(null) },
    );
  }

  function isSelected(row: DiffRow) {
    if (!selection || selection.side !== sideOf(row)) return false;
    return numberOf(row) >= selection.first && numberOf(row) <= selection.last;
  }

  return (
    <div className="hunk-diff" onMouseUp={() => setAnchor(null)} onMouseLeave={() => setAnchor(null)}>
      {diff.hunks.map((hunk, index) => (
        <table key={index}>
          <caption>{hunk.header}</caption>
          <tbody>
            {hunk.rows.map((row, rowIndex) => {
              const here = located.filter(
                (comment) => comment.side === sideOf(row) && comment.lastLine === numberOf(row),
              );
              const isFormHere = anchor === null && selection?.side === sideOf(row) && selection.last === numberOf(row);
              return [
                <tr
                  key={rowIndex}
                  data-line={row.type}
                  data-selected={isSelected(row)}
                  title="Clique para comentar. Arraste ou Shift+clique para selecionar várias linhas."
                  onMouseDown={(event) => startDrag(row, event)}
                  onMouseEnter={() => dragOver(row)}
                  onContextMenu={(event) =>
                    showContextMenu(event, [
                      { label: "Comentar esta linha", onSelect: () => choose(row, false) },
                      { label: "Copiar linha", onSelect: () => void navigator.clipboard.writeText(row.text) },
                    ])
                  }
                >
                  <td className="number">{row.oldNumber}</td>
                  <td className="number">{row.newNumber}</td>
                  <td className="code">
                    {MARKS[row.type]} {row.text}
                  </td>
                </tr>,
                ...here.map((comment) => (
                  <tr key={comment.id} className="comment-row">
                    <td colSpan={3}>
                      <CommentThread projectId={projectId} comment={comment} isOutdated={false} />
                    </td>
                  </tr>
                )),
                isFormHere && selection && (
                  <tr key="form" className="comment-row">
                    <td colSpan={3}>
                      <CommentForm
                        label={
                          selection.first === selection.last
                            ? `Comentar a linha ${selection.first}`
                            : `Comentar as linhas ${selection.first}-${selection.last}`
                        }
                        isSaving={add.isPending}
                        error={add.error?.message}
                        onSave={save}
                        onCancel={() => setSelection(null)}
                      />
                    </td>
                  </tr>
                ),
              ];
            })}
          </tbody>
        </table>
      ))}
      {truncated && (
        <p className="review-note">Arquivo muito grande: só o começo da mudança aparece aqui.</p>
      )}
      {lost.length > 0 && (
        <section className="comment-lost">
          <h3>Comentários que não acham mais suas linhas</h3>
          {lost.map((comment) => (
            <CommentThread key={comment.id} projectId={projectId} comment={comment} isOutdated />
          ))}
        </section>
      )}
    </div>
  );
}
