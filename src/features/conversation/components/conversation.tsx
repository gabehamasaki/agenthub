import { Notice } from "hamasakis-ui/notice";
import { type ComponentType, type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { useEntries, useTasks } from "../api/conversation";
import type { Task } from "../types/conversation";
import { MessageQueue } from "./message-queue";
import { type Skill, TaskComposer } from "./task-composer";
import { TaskThread } from "./task-thread";

interface ConversationProps {
  projectId: string;
  agentId: string;
  agentName: string;
  /** What to do when the agent's CLI is missing. */
  installHelp: string;
  /** The agent's face, beside its answers. */
  avatar: ReactNode;
  onOpenDocument: (path: string) => void;
  /** What the user may name with `/`. */
  skills: Skill[];
  /** The name of whoever delegated a task to this agent. */
  nameOf: (agentId: string) => string;
  /** A control that puts spoken words in the message. */
  Dictation?: ComponentType<{ onText: (text: string) => void; onDraft: (text: string | null) => void }>;
  /** A control that reads an answer aloud. */
  listen?: (text: string) => ReactNode;
  /** Shown right above the composer, e.g. permission requests. */
  children?: ReactNode;
}

const BOTTOM_TOLERANCE = 40;

export function Conversation({
  projectId,
  agentId,
  agentName,
  installHelp,
  avatar,
  onOpenDocument,
  skills,
  nameOf,
  Dictation,
  listen,
  children,
}: ConversationProps) {
  const tasks = useTasks(projectId, agentId);
  const entries = useEntries(projectId, agentId);
  const scroller = useRef<HTMLDivElement>(null);
  const followsBottom = useRef(true);
  const [restored, setRestored] = useState<{ text: string; id: number } | null>(null);
  // A message or request that waits for the agent shows in the queue, not in the thread, until it is read.
  const hasReply = (taskId: string) => entries.data?.some((entry) => entry.taskId === taskId);
  const isWaiting = (task: Task) => task.status === "queued" && !hasReply(task.id);
  const queue = tasks.data?.filter(isWaiting) ?? [];
  const error = tasks.error ?? entries.error;

  useLayoutEffect(() => {
    const element = scroller.current;
    if (element && followsBottom.current) element.scrollTop = element.scrollHeight;
  }, [tasks.data, entries.data, children]);

  return (
    <div className="conversation">
      <div
        className="thread-list"
        ref={scroller}
        onScroll={({ currentTarget: element }) => {
          const distance = element.scrollHeight - element.scrollTop - element.clientHeight;
          followsBottom.current = distance < BOTTOM_TOLERANCE;
        }}
      >
        {error && <Notice variant="error">{error.message}</Notice>}
        {tasks.data?.length === 0 && (
          <div className="blank">
            {avatar}
            <h3>{agentName} está sem tarefas aqui</h3>
            <p>Conte o que precisa. O trabalho acontece na pasta do projeto.</p>
          </div>
        )}
        {tasks.data?.filter((task) => !isWaiting(task)).map((task) => (
          <TaskThread
            key={task.id}
            task={task}
            delegator={task.delegatorId === null ? undefined : nameOf(task.delegatorId)}
            entries={entries.data?.filter((entry) => entry.taskId === task.id) ?? []}
            installHelp={installHelp}
            avatar={avatar}
            onOpenDocument={onOpenDocument}
            listen={listen}
            isLatest={task.id === tasks.data.at(-1)?.id}
          />
        ))}
      </div>
      {children}
      <MessageQueue
        messages={queue}
        nameOf={nameOf}
        onEdit={(text) => setRestored({ text, id: (restored?.id ?? 0) + 1 })}
      />
      <TaskComposer
        restored={restored}
        projectId={projectId}
        agentId={agentId}
        agentName={agentName}
        skills={skills}
        Dictation={Dictation}
        onAssigned={() => {
          followsBottom.current = true;
        }}
      />
    </div>
  );
}
