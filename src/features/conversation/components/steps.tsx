import type { FileChange } from "../../../types/file-change";
import { DiffView } from "hamasakis-ui/chat/diff-view";
import { diffLines } from "../../../utils/line-diff";
import { describeSteps, type ToolEntry } from "../utils/steps";

interface StepsProps {
  tools: ToolEntry[];
  taskIsOpen: boolean;
}

function EditedFile({ change }: { change: FileChange }) {
  const lines = diffLines(change.oldText, change.newText);
  const added = lines.filter(({ type }) => type === "added").length;
  const removed = lines.filter(({ type }) => type === "removed").length;
  const name = change.path.split(/[\\/]/).pop();

  return (
    <details className="file-card">
      <summary>
        <strong>{name}</strong>
        <code title={change.path}>{`\u200e${change.path}`}</code>
        <span>
          {change.oldText === null && "novo "}
          <ins>+{added}</ins> <del>-{removed}</del>
        </span>
      </summary>
      <DiffView file={change.path} oldText={change.oldText} newText={change.newText} />
    </details>
  );
}

export function Steps({ tools, taskIsOpen }: StepsProps) {
  const isRunning = ({ status }: ToolEntry) => taskIsOpen && status === "running";
  const finished = tools.filter((tool) => !isRunning(tool));
  const isEdit = ({ status, changes }: ToolEntry) => status === "completed" && changes.length > 0;
  const plain = finished.filter((tool) => !isEdit(tool));
  const edits = finished.filter(isEdit).flatMap(({ changes }) => changes);

  return (
    <div className="steps">
      {plain.length > 0 && (
        <details>
          <summary>{describeSteps(plain)}</summary>
          <ul>
            {plain.map(({ id, title, status, changes }) => (
              <li key={id} data-failed={status !== "completed"}>
                {changes.length > 0 ? (
                  <details>
                    <summary>
                      <code>{title || "Ferramenta"}</code>
                    </summary>
                    {changes.map((change, index) => (
                      <DiffView key={index} file={change.path} oldText={change.oldText} newText={change.newText} />
                    ))}
                  </details>
                ) : (
                  <code>{title || "Ferramenta"}</code>
                )}
                {status !== "completed" && <span>{status === "running" ? "interrompida" : "falhou"}</span>}
              </li>
            ))}
          </ul>
        </details>
      )}
      {edits.map((change, index) => (
        <EditedFile key={`${change.path}-${index}`} change={change} />
      ))}
      {tools.filter(isRunning).map(({ id, title }) => (
        <p key={id} className="running-step">
          <code>{title || "Usando uma ferramenta"}</code>
        </p>
      ))}
    </div>
  );
}
