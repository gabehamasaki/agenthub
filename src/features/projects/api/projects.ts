import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import type { TeamChoice } from "./teams";

export interface Project {
  id: string;
  teamId: string;
  name: string;
  path: string;
}

export const projectsKey = ["projects"];
export const teamsKey = ["teams"];

export function useProjects() {
  return useQuery({
    queryKey: projectsKey,
    queryFn: () => callCommand<Project[]>("list_projects"),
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
