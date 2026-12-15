import type { ReactNode } from "react";
import { Markdown } from "../../../components/markdown";
import { imagePathsIn } from "../utils/image-paths";
import { ImageStrip } from "./image-strip";
import { PixelIcon } from "../../../components/pixel-icon";
import { useAssignTask, useCancelTask } from "../api/conversation";
import type { Entry, Task, TaskFailure } from "../types/conversation";
import { splitChoices } from "../../../utils/choices";
import { groupSteps, type ToolEntry } from "../utils/steps";
import { ContinueOverLimit, LIMIT_NOTICE } from "./continue-over-limit";
import { PlanSteps } from "./plan-steps";
import { Steps } from "./steps";

interface TaskThreadProps {
  task: Task;
  /** Who passed the task on. Absent when it came from the user. */
  delegator?: string;
  entries: Entry[];
  installHelp: string;
  avatar: ReactNode;
  onOpenDocument: (path: string) => void;
  /** A control that reads the answer aloud. */
  listen?: (text: string) => ReactNode;
  /** The latest task, whose final question the user may still answer with a click. */
  isLatest: boolean;
}

// The app ends every request that carries a card with this line.
const CARD_LINE = /\n*Este é o card #(\d+) do quadro, "(.*)"\.$/s;

/** A request from a colleague, which is not something the user wrote, so it is not a user bubble. */
function RequestCard({
  from,
  description,
}: {
  from: string;
  description: string;
}) {
  const card = CARD_LINE.exec(description);
  return (
    <section className="request" aria-label={`Pedido de ${from}`}>
      <header>
        <strong>Pedido de {from}</strong>
        {card && (
          <span className="request-card">
            card #{card[1]} · {card[2]}
          </span>
        )}
      </header>
      <p>{card ? description.slice(0, card.index) : description}</p>
    </section>
  );
}

const STATUS_LABELS = {
  queued: "Na fila",
  running: "Trabalhando…",
  waiting: "Esperando o time terminar…",
  cancelled: "Tarefa cancelada",
  failed: null,
};

export function TaskThread({
  task,
  delegator,
  entries,
  installHelp,
  avatar,
  onOpenDocument,
  listen,
  isLatest,
}: TaskThreadProps) {
  const cancelTask = useCancelTask();
  const assignTask = useAssignTask(task.projectId, task.assigneeId);
  const isOpen =
    task.status === "queued" ||
    task.status === "running" ||
    task.status === "waiting";
  const blocks = groupSteps(entries);
  const hasReply = blocks.length > 0 || task.status !== "done";
  const error = cancelTask.error ?? assignTask.error;
  const answer = entries
    .flatMap((entry) =>
      entry.kind === "text" ? [splitChoices(entry.text).text] : [],
    )
    .join("\n\n");
  const stoppedByLimit =
    task.status === "cancelled" &&
    entries.some(
      (entry) => entry.kind === "text" && entry.text.startsWith(LIMIT_NOTICE),
    );
  const lastBlock = blocks.at(-1);
  const answerable =
    isLatest && task.status === "done" && lastBlock?.kind !== "steps"
      ? lastBlock?.id
      : undefined;

  return (
    <article className="thread">
      {delegator ? (
        <RequestCard from={delegator} description={task.description} />
      ) : (
        <p className="bubble">{task.description}</p>
      )}
      <ImageStrip paths={imagePathsIn(task.description)} />
      {hasReply && (
        <div className="reply">
          {avatar}
          <div className="reply-body">
            {blocks.map((block) =>
              block.kind === "steps" ? (
                <Steps key={block.id} tools={block.tools} taskIsOpen={isOpen} />
              ) : (
                <MessageView
                  key={block.id}
                  entry={block.entry}
                  onOpenDocument={onOpenDocument}
                  onChoose={
                    block.id === answerable && !assignTask.isPending
                      ? assignTask.mutate
                      : undefined
                  }
                />
              ),
            )}
            {answer && !isOpen && listen?.(answer)}
            {task.status === "failed" && (
              <FailureMessage
                failure={task.failure}
                installHelp={installHelp}
              />
            )}
            {error && (
              <p className="error" role="alert">
                {error.message}
              </p>
            )}
            {task.status !== "done" && (
              <footer className="actions">
                {STATUS_LABELS[task.status] && (
                  <span>{STATUS_LABELS[task.status]}</span>
                )}
                {isOpen ? (
                  <button
                    type="button"
                    className="button quiet"
                    aria-label="Cancelar tarefa"
                    title="Cancelar tarefa"
                    disabled={cancelTask.isPending}
                    onClick={() => cancelTask.mutate(task.id)}
                  >
                    <PixelIcon name="stop" />
                  </button>
                ) : (
                  <button
                    type="button"
                    className="button quiet"
                    aria-label="Enviar de novo"
                    title="Enviar de novo"
                    disabled={assignTask.isPending}
                    onClick={() => assignTask.mutate(task.description)}
                  >
                    <PixelIcon name="retry" />
                  </button>
                )}
                {stoppedByLimit && <ContinueOverLimit task={task} />}
              </footer>
            )}
          </div>
        </div>
      )}
    </article>
  );
}

interface MessageViewProps {
  entry: Exclude<Entry, ToolEntry>;
  onOpenDocument: (path: string) => void;
  /** Absent once the question was answered or another task came after it. */
  onChoose?: (answer: string) => void;
}

function MessageView({ entry, onOpenDocument, onChoose }: MessageViewProps) {
  switch (entry.kind) {
    case "text": {
      const { text, choices } = splitChoices(entry.text);
      return (
        <>
          <Markdown text={text} onOpenDocument={onOpenDocument} />
          <ImageStrip paths={imagePathsIn(text)} />
          {choices.length > 0 && (
            <div
              className="choices"
              role="group"
              aria-label="Respostas sugeridas"
            >
              {choices.map(({ label, isRecommended }) => (
                <button
                  key={label}
                  type="button"
                  className={isRecommended ? "button primary" : "button"}
                  disabled={!onChoose}
                  onClick={() => onChoose?.(label)}
                >
                  {label}
                  {isRecommended && <small>recomendado</small>}
                </button>
              ))}
              {onChoose && (
                <small>Ou responda com as suas palavras, abaixo.</small>
              )}
            </div>
          )}
        </>
      );
    }
    case "chatLost":
      return (
        <p className="notice">
          O chat anterior não pôde ser retomado. O guaxinim começou um novo e só
          lembra da última nota de passagem, se houver.
        </p>
      );
    case "plan":
      return <PlanSteps steps={entry.steps} />;
    case "handoff":
      return (
        <details className="notice">
          <summary>Começou um chat novo. Ver a nota que ficou</summary>
          <Markdown text={entry.note} onOpenDocument={onOpenDocument} />
        </details>
      );
  }
}

function FailureMessage({
  failure,
  installHelp,
}: {
  failure: TaskFailure;
  installHelp: string;
}) {
  switch (failure.code) {
    case "interrupted":
      return (
        <p className="error">
          O AgentHub foi fechado antes de a tarefa terminar.
        </p>
      );
    case "refused":
      return (
        <p className="error">O modelo se recusou a continuar esta tarefa.</p>
      );
    case "limitReached":
      return (
        <p className="error">
          A tarefa parou ao atingir um limite de uso, do turno ou do plano. Se
          foi o do plano, peça de novo quando ele renovar (horários no painel
          Planos) ou ligue “Voltar sozinho” nos ajustes do projeto.
        </p>
      );
    case "programNotFound":
      return (
        <p className="error">
          A CLI deste guaxinim não está instalada. {installHelp}
        </p>
      );
    case "loginRequired":
      return (
        <p className="error">
          A CLI pede login. Entre pelo painel Planos e envie de novo.
        </p>
      );
    case "modelUnavailable":
      return (
        <p className="error">
          A CLI não oferece mais o modelo ou esforço “{failure.detail}”. Escolha
          outro no Perfil e envie de novo.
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
