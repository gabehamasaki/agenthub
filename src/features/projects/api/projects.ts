import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

export interface Project {
  id: string;
  name: string;
  path: string;
}

const projectsKey = ["projects"];

export function useProjects() {
  return useQuery({
    queryKey: projectsKey,
    queryFn: () => callCommand<Project[]>("list_projects"),
  });
}

export function useCreateProject() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: { name: string; path: string }) =>
      callCommand<Project>("create_project", input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: projectsKey }),
  });
}
