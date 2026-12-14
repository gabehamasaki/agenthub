import { useAssignTask, useCancelTask } from "../api/conversation";
import type { Entry, Task, TaskFailure } from "../types/conversation";

interface TaskThreadProps {
  task: Task;
  entries: Entry[];
  setup: { install: string; login: string };
}

const TOOL_STATUS_LABELS = { running: "em andamento", completed: "concluído", failed: "falhou" };

export function TaskThread({ task, entries, setup }: TaskThreadProps) {
  const cancelTask = useCancelTask();
  const assignTask = useAssignTask(task.assigneeId);
  const isOpen = task.status === "queued" || task.status === "running";
  const canResend = task.status === "failed" || task.status === "cancelled";
  const error = cancelTask.error ?? assignTask.error;

  return (
    <article className="thread">
      <p className="bubble">{task.description}</p>
      {entries.map((entry) => (
        <EntryView key={entry.id} entry={entry} taskIsOpen={isOpen} />
      ))}
      {task.status === "failed" && <FailureMessage failure={task.failure} setup={setup} />}
      {error && (
        <p className="error" role="alert">
          {error.message}
        </p>
      )}
      <footer className="actions">
        {task.status === "queued" && <span>Na fila</span>}
        {task.status === "running" && <span>Trabalhando…</span>}
        {task.status === "cancelled" && <span>Tarefa cancelada</span>}
        {isOpen && (
          <button
            type="button"
            className="button"
            disabled={cancelTask.isPending}
            onClick={() => cancelTask.mutate(task.id)}
          >
            Cancelar tarefa
          </button>
        )}
        {canResend && (
          <button
            type="button"
            className="button"
            disabled={assignTask.isPending}
            onClick={() => assignTask.mutate(task.description)}
          >
            Enviar de novo
          </button>
        )}
      </footer>
    </article>
  );
}

function EntryView({ entry, taskIsOpen }: { entry: Entry; taskIsOpen: boolean }) {
  switch (entry.kind) {
    case "text":
      return <p className="answer">{entry.text}</p>;
    case "tool": {
      const wasInterrupted = entry.status === "running" && !taskIsOpen;
      return (
        <p className="tool" data-status={wasInterrupted ? "failed" : entry.status}>
          <span className="tool-title">{entry.title || "Ferramenta"}</span>
          <span>{wasInterrupted ? "interrompido" : TOOL_STATUS_LABELS[entry.status]}</span>
        </p>
      );
    }
    case "chatLost":
      return (
        <p className="notice">
          O chat anterior não pôde ser retomado. O guaxinim começou um novo e só lembra da última nota
          de passagem, se houver.
        </p>
      );
    case "handoff":
      return (
        <details className="notice">
          <summary>Começou um chat novo. Ver a nota que ficou</summary>
          <p className="answer">{entry.note}</p>
        </details>
      );
  }
}

function FailureMessage({ failure, setup }: { failure: TaskFailure; setup: TaskThreadProps["setup"] }) {
  switch (failure.code) {
    case "interrupted":
      return <p className="error">O AgentHub foi fechado antes de a tarefa terminar.</p>;
    case "refused":
      return <p className="error">O modelo se recusou a continuar esta tarefa.</p>;
    case "limitReached":
      return <p className="error">A CLI parou ao atingir o limite de uso deste turno.</p>;
    case "programNotFound":
      return <p className="error">A CLI deste guaxinim não está instalada. {setup.install}</p>;
    case "loginRequired":
      return (
        <p className="error">
          A CLI pede login. Rode <code>{setup.login}</code> no terminal, entre na sua conta e envie de
          novo.
        </p>
      );
    case "unexpected":
      return (
        <div className="error">
          <p>O agente parou com um erro:</p>
          <pre>{failure.detail}</pre>
        </div>
      );
  }
}
