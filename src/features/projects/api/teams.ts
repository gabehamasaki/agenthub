import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { type Project, projectsKey, teamsKey } from "./projects";

export interface Team {
  id: string;
  name: string;
}

export type TeamChoice = { type: "existing"; id: string } | { type: "new"; name: string };

export function useTeams() {
  return useQuery({
    queryKey: teamsKey,
    queryFn: () => callCommand<Team[]>("list_teams"),
  });
}

export function useChangeTeam(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (team: TeamChoice) => callCommand<Project>("change_team", { projectId, team }),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: projectsKey }),
        queryClient.invalidateQueries({ queryKey: teamsKey }),
      ]),
  });
}
