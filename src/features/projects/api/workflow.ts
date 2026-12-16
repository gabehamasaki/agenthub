import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

const workflowKey = (projectId: string) => ["workflow-enabled", projectId];
const autoMergeKey = (projectId: string) => ["auto-merge", projectId];

/** Whether tasks about cards get a run and a worktree of their own. */
export function useWorkflowEnabled(projectId: string) {
  return useQuery({
    queryKey: workflowKey(projectId),
    queryFn: () => callCommand<boolean>("read_workflow_enabled", { projectId }),
  });
}

export function useSetWorkflowEnabled(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (enabled: boolean) => callCommand<null>("save_workflow_enabled", { projectId, enabled }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: workflowKey(projectId) }),
  });
}

/** Whether an autonomous card that passed its gates merges without waiting for the user. */
export function useAutoMerge(projectId: string) {
  return useQuery({
    queryKey: autoMergeKey(projectId),
    queryFn: () => callCommand<boolean>("read_auto_merge", { projectId }),
  });
}

export function useSetAutoMerge(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (enabled: boolean) => callCommand<null>("save_auto_merge", { projectId, enabled }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: autoMergeKey(projectId) }),
  });
}
