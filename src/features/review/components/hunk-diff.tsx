import { type DiffRow, parseUnifiedDiff } from "../utils/unified-diff";

const MARKS: Record<DiffRow["type"], string> = { context: " ", added: "+", removed: "-" };

interface HunkDiffProps {
  text: string;
  truncated: boolean;
}

export function HunkDiff({ text, truncated }: HunkDiffProps) {
  const diff = parseUnifiedDiff(text);
  if (diff.kind === "binary") return <p className="review-note">Arquivo binário: não há o que mostrar linha a linha.</p>;
  if (diff.kind === "empty") return <p className="review-note">Sem mudanças de conteúdo neste arquivo.</p>;

  return (
    <div className="hunk-diff">
      {diff.hunks.map((hunk, index) => (
        <table key={index}>
          <caption>{hunk.header}</caption>
          <tbody>
            {hunk.rows.map((row, rowIndex) => (
              <tr key={rowIndex} data-line={row.type}>
                <td className="number">{row.oldNumber}</td>
                <td className="number">{row.newNumber}</td>
                <td className="code">
                  {MARKS[row.type]} {row.text}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      ))}
      {truncated && (
        <p className="review-note">Arquivo muito grande: só o começo da mudança aparece aqui.</p>
      )}
    </div>
  );
}
