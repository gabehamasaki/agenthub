import { useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

export interface GitStatus {
  /** Null when no branch is checked out. */
  branch: string | null;
  changedFiles: number;
}

/** Agents change files at any moment, so the status is read again every few seconds. */
const REFRESH_MS = 10_000;

/** `null` when the project's folder is not a git repository. */
export function useProjectGit(projectId: string) {
  return useQuery({
    queryKey: ["projects", projectId, "git"],
    queryFn: () => callCommand<GitStatus | null>("read_project_git", { projectId }),
    refetchInterval: REFRESH_MS,
  });
}
