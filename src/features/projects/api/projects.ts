import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { useListEvents } from "../../../lib/use-list-events";
import type { TeamChoice } from "./teams";

export interface ProjectBrief {
  kind: string;
  scope: string;
  tags: string[];
}

export interface Project {
  id: string;
  teamId: string;
  name: string;
  path: string;
  /** Null until the CEO or the user describes the project. */
  brief: ProjectBrief | null;
  /** What the agents may do without asking. */
  permissions: Permissions;
  /** Estimated, in millionths of a dollar. Absent: no limit. */
  cycleCostCapMicros: number | null;
  /** Whether the agents go on by themselves when the plan's usage limit resets. */
  resumesAfterLimit: boolean;
  /** Whether the CEO reports on the board from time to time. */
  ceoUpdates: boolean;
  /** Share of the context limit at which an idle agent swaps its chat for a note. 0: never. */
  idleRenewalPercent: number;
}

export type Permissions = "ask" | "insideProject" | "everything";

export const projectsKey = ["projects"];
export const teamsKey = ["teams"];
const projectsKeyOf = () => projectsKey;

/** Mount once: the CEO may describe any project. */
export function useProjectEvents() {
  useListEvents<Project>("project-changed", projectsKeyOf);
}

export function useProjects() {
  return useQuery({
    queryKey: projectsKey,
    queryFn: () => callCommand<Project[]>("list_projects"),
  });
}

export function useCloneProject() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: { url: string; parent: string; name: string; team: TeamChoice }) =>
      callCommand<Project>("clone_project", input),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: projectsKey }),
        queryClient.invalidateQueries({ queryKey: teamsKey }),
      ]),
  });
}

export function useCreateProject() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: { name: string; path: string; team: TeamChoice }) =>
      callCommand<Project>("create_project", input),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: projectsKey }),
        queryClient.invalidateQueries({ queryKey: teamsKey }),
      ]),
  });
}

export function useSetPermissions(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (permissions: Permissions) =>
      callCommand<Project>("set_permissions", { projectId, permissions }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: projectsKey }),
  });
}

export function useSetCycleCostCap(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (micros: number | null) => callCommand<Project>("set_cycle_cost_cap", { projectId, micros }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: projectsKey }),
  });
}

export function useSetResumesAfterLimit(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (resumes: boolean) => callCommand<Project>("set_resumes_after_limit", { projectId, resumes }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: projectsKey }),
  });
}

export function useSetCeoUpdates(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (on: boolean) => callCommand<Project>("set_ceo_updates", { projectId, on }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: projectsKey }),
  });
}

export function useSetIdleRenewalPercent(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (percent: number) => callCommand<Project>("set_idle_renewal_percent", { projectId, percent }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: projectsKey }),
  });
}

/** Renews the chat of every idle agent of the project now. Resolves to how many were renewed. */
export function useRenewIdleChats(projectId: string) {
  return useMutation({
    mutationFn: () => callCommand<number>("renew_idle_chats", { projectId }),
  });
}

export function useDescribeProject(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (brief: ProjectBrief) =>
      callCommand<Project>("describe_project", { projectId, brief }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: projectsKey }),
  });
}
