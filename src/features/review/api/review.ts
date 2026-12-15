import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

export interface ChangedFile {
  path: string;
  kind: "added" | "modified" | "deleted";
  /** Null for a binary file. */
  added: number | null;
  removed: number | null;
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
