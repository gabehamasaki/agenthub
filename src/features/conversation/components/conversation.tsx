import { type ReactNode, useLayoutEffect, useRef } from "react";
import { useEntries, useTasks } from "../api/conversation";
import { TaskComposer } from "./task-composer";
import { TaskThread } from "./task-thread";

interface ConversationProps {
  agentId: string;
  agentName: string;
  /** How to fix the agent's CLI: an instruction to install it and the command to log in. */
  setup: { install: string; login: string };
  /** Shown right above the composer, e.g. permission requests. */
  children?: ReactNode;
}

const BOTTOM_TOLERANCE = 40;

export function Conversation({ agentId, agentName, setup, children }: ConversationProps) {
  const tasks = useTasks(agentId);
  const entries = useEntries(agentId);
  const scroller = useRef<HTMLDivElement>(null);
  const followsBottom = useRef(true);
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
        {error && <p className="error">{error.message}</p>}
        {tasks.data?.length === 0 && (
          <p className="hint">
            {agentName} ainda não recebeu nenhuma tarefa. O trabalho acontece na pasta do projeto.
          </p>
        )}
        {tasks.data?.map((task) => (
          <TaskThread
            key={task.id}
            task={task}
            entries={entries.data?.filter((entry) => entry.taskId === task.id) ?? []}
            setup={setup}
          />
        ))}
      </div>
      {children}
      <TaskComposer
        agentId={agentId}
        agentName={agentName}
        onAssigned={() => {
          followsBottom.current = true;
        }}
      />
    </div>
  );
}
