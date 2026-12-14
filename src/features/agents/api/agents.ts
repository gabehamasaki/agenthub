import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import type { Agent, AgentInput } from "../types/agent";
import { contextUsageKey } from "./context-usage";

/** Without a team, it is the key of the CEO. */
export const agentsKey = (teamId: string | null) => ["agents", teamId];

export function useAgents(teamId: string) {
  return useQuery({
    queryKey: agentsKey(teamId),
    queryFn: () => callCommand<Agent[]>("list_agents", { teamId }),
  });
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
