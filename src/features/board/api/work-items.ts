import { listen } from "@tauri-apps/api/event";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { callCommand } from "../../../lib/tauri";
import { useListEvents } from "../../../lib/use-list-events";
import type { Attachment, Autonomy, CardWorkflow, Comment, DagProposal, Dependency, Playbook, WorkItem, WorkItemDraft, WorkItemEdit } from "../types/work-item";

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

const dagProposalKey = (projectId: string) => ["dagProposal", projectId];

export function useDagProposal(projectId: string) {
  const queryClient = useQueryClient();
  useEffect(() => {
    const listening = listen<string>("dag-proposal-changed", ({ payload }) => {
      void queryClient.invalidateQueries({ queryKey: dagProposalKey(payload), refetchType: "all" });
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient]);
  return useQuery({
    queryKey: dagProposalKey(projectId),
    queryFn: () => callCommand<DagProposal | null>("read_dag_proposal", { projectId }),
  });
}

export function useApproveDagProposal(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (proposal: DagProposal) => callCommand<null>("approve_dag_proposal", { projectId, proposal }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: dagProposalKey(projectId) });
      void queryClient.invalidateQueries({ queryKey: workItemsKey(projectId) });
      void queryClient.invalidateQueries({ queryKey: ["dependencies", projectId] });
    },
  });
}

export function useDiscardDagProposal(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<null>("discard_dag_proposal", { projectId }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: dagProposalKey(projectId) }),
  });
}

export function usePlaybooks() {
  return useQuery({
    queryKey: ["playbooks"],
    queryFn: () => callCommand<Playbook[]>("list_playbooks"),
    staleTime: Infinity,
  });
}

export function useRunPlaybook(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (run: { playbookId: string; subject: string }) =>
      callCommand<null>("run_playbook", { projectId, ...run }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: workItemsKey(projectId) });
      void queryClient.invalidateQueries({ queryKey: ["dependencies", projectId] });
    },
  });
}

const workflowKey = (itemId: string) => ["cardWorkflow", itemId];

export function useCardWorkflow(itemId: string) {
  return useQuery({
    queryKey: workflowKey(itemId),
    queryFn: () => callCommand<CardWorkflow>("read_work_item_workflow", { itemId }),
    refetchInterval: 3000,
  });
}

export function useSetAutonomy(itemId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (mode: Autonomy) => callCommand<null>("set_work_item_autonomy", { itemId, mode }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: workflowKey(itemId) }),
  });
}

export function useChangeDependency(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (change: { itemId: string; dependsOnId: string; add: boolean }) =>
      callCommand<null>(change.add ? "add_work_item_dependency" : "remove_work_item_dependency", {
        projectId,
        itemId: change.itemId,
        dependsOnId: change.dependsOnId,
      }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["dependencies", projectId] }),
  });
}

export function useRunActions(projectId: string, itemId: string) {
  const queryClient = useQueryClient();
  const refresh = () => queryClient.invalidateQueries({ queryKey: workflowKey(itemId) });
  const approve = useMutation({
    mutationFn: (runId: string) => callCommand<null>("approve_run_merge", { runId }),
    onSuccess: refresh,
  });
  const reopen = useMutation({
    mutationFn: (run: { runId: string; freshWorktree: boolean }) =>
      callCommand<null>("reopen_run", { projectId, ...run }),
    onSuccess: refresh,
  });
  return { approve, reopen };
}
