import { useMutation, useQueries, useQuery, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { callCommand } from "../../../lib/tauri";
import type { Agent, AgentInput } from "../types/agent";
import { contextUsageKey } from "./context-usage";

/** Without a team, it is the key of the CEO. */
export const agentsKey = (teamId: string | null) => ["agents", teamId];

const teamQuery = (teamId: string) => ({
  queryKey: agentsKey(teamId),
  queryFn: () => callCommand<Agent[]>("list_agents", { teamId }),
});

export function useAgents(teamId: string) {
  return useQuery(teamQuery(teamId));
}

/** Everyone of these teams, or `null` until all of them are read. */
export function useAgentsOfTeams(teamIds: string[]) {
  return useQueries({
    queries: teamIds.map(teamQuery),
    combine: (teams) => ({
      data: teams.every(({ data }) => data) ? teams.flatMap(({ data }) => data ?? []) : null,
      error: teams.find(({ error }) => error)?.error ?? null,
    }),
  });
}

/** Mount once: agents reorganize their team. */
export function useTeamEvents() {
  const queryClient = useQueryClient();
  useEffect(() => {
    const listening = listen<string>("team-changed", ({ payload: teamId }) => {
      void queryClient.invalidateQueries({ queryKey: agentsKey(teamId) });
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient]);
}

/** Creates the agent, or updates it when `agentId` is given. */
export function useSaveAgent(teamId: string | null, agentId?: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (agent: AgentInput) =>
      agentId
        ? callCommand<Agent>("update_agent", { agentId, agent })
        : callCommand<Agent>("create_agent", { teamId, agent }),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: agentsKey(teamId) }),
        // Switching CLI leaves the current chat behind.
        queryClient.invalidateQueries({ queryKey: contextUsageKey() }),
      ]),
  });
}

const suggestName = (teamId: string | null, except: string) =>
  callCommand<string>("suggest_agent_name", { teamId, except });

/** A name for a new agent. Forgotten when the form closes, so the next agent gets another one. */
export function useSuggestedName(teamId: string | null, isNewAgent: boolean) {
  return useQuery({
    queryKey: ["suggested-name", teamId],
    queryFn: () => suggestName(teamId, ""),
    enabled: isNewAgent,
    staleTime: Infinity,
    gcTime: 0,
  });
}

export function useAnotherName(teamId: string | null) {
  return useMutation({ mutationFn: (current: string) => suggestName(teamId, current) });
}
