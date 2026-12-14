import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import type { Agent, AgentInput } from "../types/agent";
import { contextUsageKey } from "./context-usage";

const agentsKey = (projectId: string) => ["agents", projectId];

export function useAgents(projectId: string) {
  return useQuery({
    queryKey: agentsKey(projectId),
    queryFn: () => callCommand<Agent[]>("list_agents", { projectId }),
  });
}

/** Creates the agent, or updates it when `agentId` is given. */
export function useSaveAgent(projectId: string, agentId?: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (agent: AgentInput) =>
      agentId
        ? callCommand<Agent>("update_agent", { agentId, agent })
        : callCommand<Agent>("create_agent", { projectId, agent }),
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: agentsKey(projectId) }),
        // Switching CLI leaves the current chat behind.
        queryClient.invalidateQueries({ queryKey: contextUsageKey() }),
      ]),
  });
}
