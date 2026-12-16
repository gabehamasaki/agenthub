import { Notice } from "hamasakis-ui/notice";
import type { ReactNode } from "react";
import { useArchivedEntries, useArchivedTasks } from "../api/conversation";
import { TaskThread } from "./task-thread";

interface HistoryProps {
  projectId: string;
  agentId: string;
  installHelp: string;
  avatar: ReactNode;
  onOpenDocument: (path: string) => void;
  nameOf: (agentId: string) => string;
}

/** The conversations from before each renewal of the chat, only to read. */
export function History({ projectId, agentId, installHelp, avatar, onOpenDocument, nameOf }: HistoryProps) {
  const tasks = useArchivedTasks(projectId, agentId);
  const entries = useArchivedEntries(projectId, agentId);
  const error = tasks.error ?? entries.error;

  return (
    <div className="conversation">
      <div className="thread-list">
        {error && <Notice variant="error">{error.message}</Notice>}
        {tasks.data?.length === 0 && (
          <div className="blank">
            <h3>Nenhuma conversa antiga</h3>
            <p>Quando o contexto for renovado, a conversa até ali fica guardada aqui, só para ler.</p>
          </div>
        )}
        {tasks.data?.map((task) => (
          <TaskThread
            key={task.id}
            task={task}
            delegator={task.delegatorId === null ? undefined : nameOf(task.delegatorId)}
            entries={entries.data?.filter((entry) => entry.taskId === task.id) ?? []}
            installHelp={installHelp}
            avatar={avatar}
            onOpenDocument={onOpenDocument}
            isLatest={false}
          />
        ))}
      </div>
    </div>
  );
}
