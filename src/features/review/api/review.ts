import { keepPreviousData, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

export interface ChangedFile {
  path: string;
  kind: "added" | "modified" | "deleted";
  /** Null for a binary file. */
  added: number | null;
  removed: number | null;
  /** A tracked file that the project's protected paths keep out of commits. */
  protected: boolean;
}

export interface FileDiff {
  /** The unified diff, as `git diff` prints it. */
  text: string;
  /** True when the file is so big that only its start came. */
  truncated: boolean;
}

/** Agents change files at any moment, so what changed is read again every few seconds. */
const REFRESH_MS = 5_000;

/** `null` when the project's folder is not a git repository. */
export function useProjectChanges(projectId: string) {
  return useQuery({
    queryKey: ["projects", projectId, "changes"],
    queryFn: () => callCommand<ChangedFile[] | null>("list_project_changes", { projectId }),
    refetchInterval: REFRESH_MS,
  });
}

export function useFileDiff(projectId: string, path: string) {
  return useQuery({
    queryKey: ["projects", projectId, "diff", path],
    queryFn: () => callCommand<FileDiff>("read_project_diff", { projectId, path }),
    refetchInterval: REFRESH_MS,
    // The text that is there stays while the next one comes, so that the page does not blink.
    placeholderData: keepPreviousData,
  });
}

export interface ReviewComment {
  id: string;
  path: string;
  /** "old" is a line of the file before the change, "new" a line of the file now. */
  side: "old" | "new";
  firstLine: number;
  lastLine: number;
  /** The text of the lines when the comment was written, to tell when they changed. */
  quoted: string;
  body: string;
  isResolved: boolean;
}

export type CommentDraft = Pick<ReviewComment, "path" | "side" | "firstLine" | "lastLine" | "quoted" | "body">;

export function useReviewComments(projectId: string) {
  return useQuery({
    queryKey: ["projects", projectId, "review-comments"],
    queryFn: () => callCommand<ReviewComment[]>("list_review_comments", { projectId }),
  });
}

/** Every change to a comment is followed by reading the list again. */
function useCommentMutation<Variables>(projectId: string, run: (variables: Variables) => Promise<unknown>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["projects", projectId, "review-comments"] }),
  });
}

export function useAddComment(projectId: string) {
  return useCommentMutation(projectId, (draft: CommentDraft) =>
    callCommand("add_review_comment", { projectId, draft }),
  );
}

export function useRewordComment(projectId: string) {
  return useCommentMutation(projectId, (variables: { id: string; body: string }) =>
    callCommand("reword_review_comment", variables),
  );
}

export function useResolveComment(projectId: string) {
  return useCommentMutation(projectId, (variables: { id: string; isResolved: boolean }) =>
    callCommand("resolve_review_comment", variables),
  );
}

export function useDeleteComment(projectId: string) {
  return useCommentMutation(projectId, (id: string) => callCommand("delete_review_comment", { id }));
}

/** The Markdown file as it is now in the folder, to show it rendered. */
export function useMarkdownFile(projectId: string, path: string, isEnabled: boolean) {
  return useQuery({
    queryKey: ["projects", projectId, "markdown", path],
    queryFn: () => callCommand<string>("read_document", { projectId, path }),
    enabled: isEnabled,
    refetchInterval: REFRESH_MS,
  });
}
