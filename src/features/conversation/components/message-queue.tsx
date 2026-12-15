import { PixelIcon } from "../../../components/pixel-icon";
import { useCancelTask, useSendTaskNow } from "../api/conversation";
import type { Task } from "../types/conversation";

interface MessageQueueProps {
  /** Messages and requests from colleagues that arrived while the agent was busy, in the order the agent will read them. */
  messages: Task[];
  /** The name of whoever delegated a request. */
  nameOf: (agentId: string) => string;
  /** Puts a message's text back in the composer, after it left the queue. */
  onEdit: (text: string) => void;
}

/** What the agent has not read yet: each message may be removed, edited or sent right away. */
export function MessageQueue({ messages, nameOf, onEdit }: MessageQueueProps) {
  const cancelTask = useCancelTask();
  const sendNow = useSendTaskNow();
  const error = cancelTask.error ?? sendNow.error;
  if (messages.length === 0) return null;

  return (
    <section className="message-queue" aria-label="Mensagens na fila">
      <small>Na fila: o agente lê depois de terminar o que está fazendo</small>
      <ul>
        {messages.map((message) => (
          <li key={message.id}>
            <p title={message.description}>
              {message.delegatorId !== null && <strong>Pedido de {nameOf(message.delegatorId)}: </strong>}
              {message.description}
            </p>
            <button
              type="button"
              className="button quiet"
              disabled={sendNow.isPending}
              onClick={() => sendNow.mutate(message.id)}
            >
              Enviar agora
            </button>
            {message.delegatorId === null && (
              <button
                type="button"
                className="button quiet"
                disabled={cancelTask.isPending}
                onClick={() => cancelTask.mutate(message.id, { onSuccess: () => onEdit(message.description) })}
              >
                Editar
              </button>
            )}
            <button
              type="button"
              className="button quiet"
              aria-label="Apagar mensagem"
              title="Apagar mensagem"
              disabled={cancelTask.isPending}
              onClick={() => cancelTask.mutate(message.id)}
            >
              <PixelIcon name="stop" />
            </button>
          </li>
        ))}
      </ul>
      {error && (
        <p className="error" role="alert">
          {error.message}
        </p>
      )}
    </section>
  );
}
