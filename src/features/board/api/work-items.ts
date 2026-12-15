import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { useListEvents } from "../../../lib/use-list-events";
import type { WorkItem, WorkItemDraft, WorkItemEdit } from "../types/work-item";

export const workItemsKey = (projectId: string) => ["workItems", projectId];
const workItemsKeyOf = (item: WorkItem) => workItemsKey(item.projectId);

/** Mount once: agents change the board of any project. */
export function useWorkItemEvents() {
  useListEvents<WorkItem>("work-item-changed", workItemsKeyOf);
}

export function useWorkItems(projectId: string) {
  return useQuery({
    queryKey: workItemsKey(projectId),
    queryFn: () => callCommand<WorkItem[]>("list_work_items", { projectId }),
  });
}

export function useCreateWorkItem(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (draft: WorkItemDraft) =>
      callCommand<WorkItem>("create_work_item", { projectId, draft }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: workItemsKey(projectId) }),
  });
}

export function useEditWorkItem(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, edit }: { id: string; edit: WorkItemEdit }) =>
      callCommand<WorkItem>("edit_work_item", { id, edit }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: workItemsKey(projectId) }),
  });
}
