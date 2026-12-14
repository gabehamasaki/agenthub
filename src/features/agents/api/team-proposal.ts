import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { callCommand } from "../../../lib/tauri";
import type { Candidate } from "../types/candidate";
import { agentsKey } from "./agents";

const proposalKey = (projectId: string) => ["team-proposal", projectId];

/**
 * Who the CEO wants to hire, or an empty list. The user's changes stay in the cache while another
 * project is on screen, until they hire or the CEO sends another proposal.
 */
export function useTeamProposal(projectId: string) {
  return useQuery({
    queryKey: proposalKey(projectId),
    queryFn: () => callCommand<Candidate[]>("list_candidates", { projectId }),
    staleTime: Infinity,
    gcTime: Infinity,
  });
}

/** Mount once: a proposal may arrive while another project is on screen. */
export function useProposalEvents() {
  const queryClient = useQueryClient();

  useEffect(() => {
    const listening = listen<string>("proposal-changed", ({ payload: projectId }) => {
      void queryClient.invalidateQueries({ queryKey: proposalKey(projectId), refetchType: "all" });
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient]);
}

export function useEditProposal(projectId: string) {
  const queryClient = useQueryClient();
  return (change: (candidates: Candidate[]) => Candidate[]) =>
    queryClient.setQueryData<Candidate[]>(
      proposalKey(projectId),
      (current) => current && change(current),
    );
}

export function useDiscardProposal(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<null>("discard_proposal", { projectId }),
    onSuccess: () => queryClient.setQueryData<Candidate[]>(proposalKey(projectId), []),
  });
}

export function useHireTeam(projectId: string, teamId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (members: Candidate[]) => callCommand<null>("hire_team", { projectId, members }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: agentsKey(teamId) });
      queryClient.setQueryData<Candidate[]>(proposalKey(projectId), []);
    },
  });
}
