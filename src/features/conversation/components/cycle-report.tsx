import { useEffect, useRef } from "react";
import { Markdown } from "../../../components/markdown";
import { type ReportedTask, useCycleReport } from "../api/cycle-report";
import { formatCost } from "../../usage/utils/summarize";
import { describeFailure } from "../utils/describe-failure";
import { describeSteps, type ToolEntry } from "../utils/steps";

interface CycleReportProps {
  /** Any task of the cycle. */
  taskId: string;
  onOpenDocument: (path: string) => void;
  onClose: () => void;
}

const STATUS_LABELS = {
  queued: "Na fila",
  running: "Trabalhando",
  waiting: "Esperando o time",
  done: "Concluída",
  cancelled: "Cancelada",
  failed: "Parou",
};

export function CycleReport({
  taskId,
  onOpenDocument,
  onClose,
}: CycleReportProps) {
  const report = useCycleReport(taskId);
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);

  return (
    <dialog
      ref={dialog}
      className="window cycle-report"
      aria-label="Relatório do ciclo"
      onClose={onClose}
    >
      <h2 className="window-title">Relatório do ciclo</h2>
      {report.data && <CycleCost tasks={report.data} />}
      {report.isPending && <p>Lendo o que foi feito…</p>}
      {report.error && (
        <p className="error" role="alert">
          {report.error.message}
        </p>
      )}
      {report.data?.map((task) => (
        <ReportedTaskView
          key={task.id}
          task={task}
          onOpenDocument={onOpenDocument}
        />
      ))}
      <footer className="actions">
        <button
          type="button"
          className="button"
          onClick={() => dialog.current?.close()}
        >
          Fechar
        </button>
      </footer>
    </dialog>
  );
}

/** The sum of what the tasks spent. Says so when some of them have no price or no count. */
function CycleCost({ tasks }: { tasks: ReportedTask[] }) {
  const priced = tasks.filter((task) => task.costMicros !== null);
  if (priced.length === 0) return null;
  const micros = priced.reduce((sum, task) => sum + (task.costMicros ?? 0), 0);
  return (
    <p className="hint">
      Custo estimado do ciclo: {formatCost(micros)}
      {priced.length < tasks.length &&
        " (sem as tarefas que não têm o gasto registrado)"}
    </p>
  );
}

interface ReportedTaskViewProps {
  task: ReportedTask;
  onOpenDocument: (path: string) => void;
}

function ReportedTaskView({ task, onOpenDocument }: ReportedTaskViewProps) {
  const tools = task.entries.filter(
    (entry): entry is ToolEntry => entry.kind === "tool",
  );
  const answer = task.entries.findLast((entry) => entry.kind === "text");
  const who = task.agentName
    ? `${task.agentName} (${task.roleTitle})`
    : "Alguém que saiu do time";

  return (
    <article
      className="reported-task"
      data-delegated={task.delegatorId !== null}
    >
      <header>
        <strong>{who}</strong>
        <span data-status={task.status}>
          {STATUS_LABELS[task.status]}
          {task.costMicros !== null && ` · ${formatCost(task.costMicros)}`}
        </span>
      </header>
      <p className="bubble">{task.description}</p>
      {tools.length > 0 && (
        <p className="steps-summary">{describeSteps(tools)}.</p>
      )}
      {task.status === "failed" && (
        <p className="error">{describeFailure(task.failure)}</p>
      )}
      {answer?.kind === "text" && (
        <Markdown text={answer.text} onOpenDocument={onOpenDocument} />
      )}
    </article>
  );
}
