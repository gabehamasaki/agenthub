import { FileDiff } from "../../../components/file-diff";
import { describeSteps, type ToolEntry } from "../utils/steps";

interface StepsProps {
  tools: ToolEntry[];
  taskIsOpen: boolean;
}

export function Steps({ tools, taskIsOpen }: StepsProps) {
  const isRunning = ({ status }: ToolEntry) => taskIsOpen && status === "running";
  const finished = tools.filter((tool) => !isRunning(tool));

  return (
    <div className="steps">
      {finished.length > 0 && (
        <details>
          <summary>{describeSteps(finished)}</summary>
          <ul>
            {finished.map(({ id, title, status, changes }) => (
              <li key={id} data-failed={status !== "completed"}>
                {changes.length > 0 ? (
                  <details>
                    <summary>
                      <code>{title || "Ferramenta"}</code>
                    </summary>
                    {changes.map((change, index) => (
                      <FileDiff key={index} change={change} />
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
      {tools.filter(isRunning).map(({ id, title }) => (
        <p key={id} className="running-step">
          <code>{title || "Usando uma ferramenta"}</code>
        </p>
      ))}
    </div>
  );
}
