import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import type { Provider } from "../types/agent";
import type { Candidate } from "../types/candidate";
import { agentsKey } from "./agents";

const proposalKey = (projectId: string) => ["team-proposal", projectId];

/**
 * Runs only through `refetch`. The scan, and the user's changes to its result, stay in the cache
 * while another project is on screen.
 */
export function useTeamProposal(projectId: string, provider: Provider) {
  return useQuery({
    queryKey: proposalKey(projectId),
    queryFn: () => callCommand<Candidate[]>("propose_team", { projectId, provider }),
    enabled: false,
    staleTime: Infinity,
    gcTime: Infinity,
  });
}

export function useCancelProposal(projectId: string) {
  return useMutation({
    mutationFn: () => callCommand<null>("cancel_team_proposal", { projectId }),
  });
}

export function useEditProposal(projectId: string) {
  const queryClient = useQueryClient();
  const queryKey = proposalKey(projectId);
  return {
    edit: (change: (candidates: Candidate[]) => Candidate[]) =>
      queryClient.setQueryData<Candidate[]>(queryKey, (current) => current && change(current)),
    discard: () => queryClient.resetQueries({ queryKey }),
  };
}

export function useHireTeam(projectId: string, teamId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (members: Candidate[]) => callCommand<null>("hire_team", { teamId, members }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: agentsKey(teamId) });
      await queryClient.resetQueries({ queryKey: proposalKey(projectId) });
    },
  });
}
