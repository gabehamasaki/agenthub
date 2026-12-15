import { useMutation, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

/** Whatever git does changes what is left to review, so the project's git queries are read again. */
function useGitMutation<Variables>(projectId: string, run: (variables: Variables) => Promise<unknown>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["projects", projectId] }),
  });
}

export function useCommitChanges(projectId: string) {
  return useGitMutation(projectId, ({ message, files }: { message: string; files: string[] }) =>
    callCommand("commit_project_changes", { projectId, message, files }),
  );
}

export function usePush(projectId: string) {
  return useGitMutation(projectId, () => callCommand("push_project", { projectId }));
}

export function usePull(projectId: string) {
  return useGitMutation(projectId, () => callCommand("pull_project", { projectId }));
}

/** The agent reads what changed and writes the message; nothing is committed. */
export function useSuggestCommitMessage(projectId: string) {
  return useMutation({
    mutationFn: (agentId: string) => callCommand<string>("suggest_commit_message", { projectId, agentId }),
  });
}
