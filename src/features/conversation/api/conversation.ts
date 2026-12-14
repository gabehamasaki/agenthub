import { useMutation, useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { useListEvents } from "../../../lib/use-list-events";
import type { Entry, Task } from "../types/conversation";

const tasksKey = (agentId: string) => ["tasks", agentId];
const entriesKey = (agentId: string) => ["entries", agentId];
const tasksKeyOf = (task: Task) => tasksKey(task.assigneeId);
const entriesKeyOf = (entry: Entry) => entriesKey(entry.agentId);

/** Mount once: conversations opened before stay current while another one is on screen. */
export function useConversationEvents() {
  useListEvents<Task>("task-changed", tasksKeyOf);
  useListEvents<Entry>("entry-changed", entriesKeyOf);
}

export function useTasks(agentId: string) {
  return useQuery({
    queryKey: tasksKey(agentId),
    queryFn: () => callCommand<Task[]>("list_tasks", { agentId }),
  });
}

export function useEntries(agentId: string) {
  return useQuery({
    queryKey: entriesKey(agentId),
    queryFn: () => callCommand<Entry[]>("list_entries", { agentId }),
  });
}

export function useAssignTask(agentId: string) {
  return useMutation({
    mutationFn: (description: string) =>
      callCommand<Task>("assign_task", { agentId, description }),
  });
}

export function useCancelTask() {
  return useMutation({
    mutationFn: (taskId: string) => callCommand<null>("cancel_task", { taskId }),
  });
}
