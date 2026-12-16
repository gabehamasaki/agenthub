import { Message } from "hamasakis-ui/chat/message";
import { Badge } from "hamasakis-ui/badge";
import { Button } from "hamasakis-ui/button";
import { Notice } from "hamasakis-ui/notice";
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
    <Message role="assistant" author={`Pedido de ${from}`}>
      {card && <Badge className="self-start">card #{card[1]} · {card[2]}</Badge>}
      <p>{card ? description.slice(0, card.index) : description}</p>
    </Message>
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
  const failed = task.status === "failed";
  const hasReply = blocks.length > 0 || (task.status !== "done" && !failed);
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
        <Message role="user">{task.description}</Message>
      )}
      <ImageStrip paths={imagePathsIn(task.description)} />
      {hasReply && (
        <Message role="assistant" avatar={avatar} className="reply">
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
            {task.status !== "done" && !failed && (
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
        </Message>
      )}
      {task.status === "failed" && (
        <Message
          role="error"
          avatar={avatar}
          className="reply"
          onRetry={assignTask.isPending ? undefined : () => assignTask.mutate(task.description)}
        >
          <FailureMessage failure={task.failure} installHelp={installHelp} />
        </Message>
      )}
      {error && <Notice variant="error">{error.message}</Notice>}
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
                <Button
                  key={label}
                  size="sm"
                  variant={isRecommended ? "primary" : "default"}
                  disabled={!onChoose}
                  onClick={() => onChoose?.(label)}
                  className="inline-flex max-w-full items-center gap-2 text-left"
                >
                  {label}
                  {isRecommended && <span className="border-2 border-current px-1.5 text-xs font-bold uppercase">recomendado</span>}
                </Button>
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
        <Notice>
          O chat anterior não pôde ser retomado. O guaxinim começou um novo e só
          lembra da última nota de passagem, se houver.
        </Notice>
      );
    case "plan":
      return <PlanSteps steps={entry.steps} />;
    case "handoff":
      return (
        <Notice>
          <details>
            <summary className="cursor-pointer font-semibold">Começou um chat novo. Ver a nota que ficou</summary>
            <Markdown text={entry.note} onOpenDocument={onOpenDocument} />
          </details>
        </Notice>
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
        <p>
          O AgentHub foi fechado antes de a tarefa terminar.
        </p>
      );
    case "refused":
      return (
        <p>O modelo se recusou a continuar esta tarefa.</p>
      );
    case "limitReached":
      return (
        <p>
          A tarefa parou ao atingir um limite de uso, do turno ou do plano. Se
          foi o do plano, peça de novo quando ele renovar (horários no painel
          Planos) ou ligue “Voltar sozinho” nos ajustes do projeto.
        </p>
      );
    case "programNotFound":
      return (
        <p>
          A CLI deste guaxinim não está instalada. {installHelp}
        </p>
      );
    case "loginRequired":
      return (
        <p>
          A CLI pede login. Entre pelo painel Planos e envie de novo.
        </p>
      );
    case "modelUnavailable":
      return (
        <p>
          A CLI não oferece mais o modelo ou esforço “{failure.detail}”. Escolha
          outro no Perfil e envie de novo.
        </p>
      );
    case "unexpected":
      return (
        <div>
          <p>O agente parou com um erro:</p>
          <pre>{failure.detail}</pre>
        </div>
      );
  }
}
