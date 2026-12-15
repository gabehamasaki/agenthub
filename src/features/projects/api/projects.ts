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
  /** Nobody asks for permission here. */
  allowsEverything: boolean;
}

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

export function useAllowEverything(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (allows: boolean) =>
      callCommand<Project>("allow_everything", { projectId, allows }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: projectsKey }),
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
