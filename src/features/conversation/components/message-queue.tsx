import { Queue } from "hamasakis-ui/chat/queue";
import { Notice } from "hamasakis-ui/notice";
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
    <div className="flex-none border-t-[3px] border-line bg-window p-2">
      <Queue
        items={messages.map(({ id, description, delegatorId }) => ({
          id,
          text: description,
          label: delegatorId === null ? undefined : `Pedido de ${nameOf(delegatorId)}:`,
          editable: delegatorId === null,
        }))}
        onSendNow={(id) => sendNow.mutate(id)}
        onEdit={(id) => {
          const message = messages.find((queued) => queued.id === id);
          if (message) cancelTask.mutate(id, { onSuccess: () => onEdit(message.description) });
        }}
        onRemove={(id) => cancelTask.mutate(id)}
      />
      {error && <Notice variant="error">{error.message}</Notice>}
    </div>
  );
}
