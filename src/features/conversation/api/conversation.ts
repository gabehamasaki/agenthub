import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { keepPreviousData, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { playSound } from "../../../lib/sounds";
import { callCommand } from "../../../lib/tauri";
import { useListEvents } from "../../../lib/use-list-events";
import type { Entry, Task } from "../types/conversation";

const tasksKey = (projectId: string, agentId: string) => ["tasks", projectId, agentId];
const entriesKey = (projectId: string, agentId: string) => ["entries", projectId, agentId];
const archivedKey = (kind: "tasks" | "entries", projectId: string, agentId: string) => [kind, projectId, agentId, "archived"];
const tasksKeyOf = (task: Task) => tasksKey(task.projectId, task.assigneeId);
const entriesKeyOf = (entry: Entry) => entriesKey(entry.projectId, entry.agentId);

/** Mount once: conversations opened before stay current while another one is on screen. */
export function useConversationEvents() {
  useListEvents<Task>("task-changed", tasksKeyOf);
  useListEvents<Entry>("entry-changed", entriesKeyOf);
  const queryClient = useQueryClient();
  useEffect(() => {
    // The chat was renewed in the background: what was on screen moved to the history.
    const listening = listen<{ projectId: string; agentId: string }>("chat-archived", ({ payload }) =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: tasksKey(payload.projectId, payload.agentId) }),
        queryClient.invalidateQueries({ queryKey: entriesKey(payload.projectId, payload.agentId) }),
      ]),
    );
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient]);
}

export function useTasks(projectId: string, agentId: string) {
  return useQuery({
    queryKey: tasksKey(projectId, agentId),
    queryFn: () => callCommand<Task[]>("list_tasks", { projectId, agentId }),
  });
}

/** Conversations the agent left behind when its chat was renewed. They are only read. */
export function useArchivedTasks(projectId: string, agentId: string) {
  return useQuery({
    queryKey: archivedKey("tasks", projectId, agentId),
    queryFn: () => callCommand<Task[]>("list_tasks", { projectId, agentId, archived: true }),
  });
}

export function useArchivedEntries(projectId: string, agentId: string) {
  return useQuery({
    queryKey: archivedKey("entries", projectId, agentId),
    queryFn: () => callCommand<Entry[]>("list_entries", { projectId, agentId, archived: true }),
  });
}

export function useEntries(projectId: string, agentId: string) {
  return useQuery({
    queryKey: entriesKey(projectId, agentId),
    queryFn: () => callCommand<Entry[]>("list_entries", { projectId, agentId }),
  });
}

export function useAssignTask(projectId: string, agentId: string) {
  return useMutation({
    mutationFn: (description: string) =>
      callCommand<Task>("assign_task", { projectId, agentId, description }),
    onSuccess: () => playSound("sent"),
  });
}

/** For a task whose project or agent is only known when it is sent. */
export function useStartTask() {
  return useMutation({
    mutationFn: ({ projectId, agentId, description }: { projectId: string; agentId: string; description: string }) =>
      callCommand<Task>("assign_task", { projectId, agentId, description }),
  });
}

/** Forgets the conversation, so that the agent's next task starts a new chat. */
export function useClearChat(projectId: string, agentId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<null>("clear_chat", { projectId, agentId }),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: tasksKey(projectId, agentId) }),
        queryClient.invalidateQueries({ queryKey: entriesKey(projectId, agentId) }),
      ]),
  });
}

/** Swaps the chat for a note now. Resolves to false when the agent is not idle. */
export function useRenewChat(projectId: string, agentId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<boolean>("renew_agent_chat", { projectId, agentId }),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: tasksKey(projectId, agentId) }),
        queryClient.invalidateQueries({ queryKey: entriesKey(projectId, agentId) }),
      ]),
  });
}

export function useCancelTask() {
  return useMutation({
    mutationFn: (taskId: string) => callCommand<null>("cancel_task", { taskId }),
  });
}

/** Runs a queued message before the rest, stopping what the agent is doing now. */
export function useSendTaskNow() {
  return useMutation({
    mutationFn: (taskId: string) => callCommand<null>("send_task_now", { taskId }),
  });
}

/** Stops every agent in every project. */
export function useCancelAllTasks() {
  return useMutation({
    mutationFn: () => callCommand<null>("cancel_all_tasks"),
  });
}

/** Files of the project whose path contains `query`, for the composer to suggest. */
export function useProjectFiles(projectId: string, query: string | null) {
  return useQuery({
    queryKey: ["project-files", projectId, query],
    queryFn: () => callCommand<string[]>("find_project_files", { projectId, query }),
    enabled: query !== null,
    placeholderData: keepPreviousData,
  });
}

/** Keeps an image that exists only in the clipboard, so that the agent can open it by path. */
export function useSavePastedImage() {
  return useMutation({
    mutationFn: async (image: File) => {
      const extension = image.type.replace("image/", "");
      return callCommand<string>("save_pasted_image", await image.arrayBuffer(), {
        headers: { "x-file-extension": extension },
      });
    },
  });
}
