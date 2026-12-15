import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { useListEvents } from "../../../lib/use-list-events";
import type { Attachment, Comment, Dependency, WorkItem, WorkItemDraft, WorkItemEdit } from "../types/work-item";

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

export function useDependencies(projectId: string) {
  return useQuery({
    queryKey: ["dependencies", projectId],
    queryFn: () => callCommand<Dependency[]>("list_work_item_dependencies", { projectId }),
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

const attachmentsKey = (workItemId: string) => ["attachments", workItemId];
const attachmentsKeyOf = (attachment: Attachment) => attachmentsKey(attachment.workItemId);

/** Mount once: agents attach documents to cards of any project. */
export function useAttachmentEvents() {
  useListEvents<Attachment>("attachment-changed", attachmentsKeyOf);
}

export function useAttachments(workItemId: string) {
  return useQuery({
    queryKey: attachmentsKey(workItemId),
    queryFn: () => callCommand<Attachment[]>("list_attachments", { workItemId }),
  });
}

export function useAttachDocument(workItemId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (document: { name: string; content: string }) =>
      callCommand<Attachment>("attach_document", { workItemId, ...document }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: attachmentsKey(workItemId) }),
  });
}

const commentsKey = (workItemId: string) => ["comments", workItemId];
const commentsKeyOf = (comment: Comment) => commentsKey(comment.workItemId);

/** Mount once: agents comment on cards of any project. */
export function useCommentEvents() {
  useListEvents<Comment>("comment-added", commentsKeyOf);
}

export function useComments(workItemId: string) {
  return useQuery({
    queryKey: commentsKey(workItemId),
    queryFn: () => callCommand<Comment[]>("list_comments", { workItemId }),
  });
}

export function useAddComment(workItemId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (body: string) => callCommand<Comment>("add_comment", { workItemId, body }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: commentsKey(workItemId) }),
  });
}
