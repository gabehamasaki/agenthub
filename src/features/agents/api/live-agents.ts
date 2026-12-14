import { useMutation, useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { useListEvents } from "../../../lib/use-list-events";
import type { LiveAgent } from "../types/live-agent";

const liveAgentsKey = () => ["live-agents"];

/** What each agent is doing now. Agents that did nothing since the app opened are absent. */
export function useLiveAgents() {
  useListEvents<LiveAgent>("agent-changed", liveAgentsKey);
  return useQuery({
    queryKey: liveAgentsKey(),
    queryFn: () => callCommand<LiveAgent[]>("list_working_agents"),
    staleTime: Infinity,
  });
}

export function useAnswerPermission(projectId: string, agentId: string) {
  return useMutation({
    mutationFn: (answer: { permissionId: number; optionId: string }) =>
      callCommand<null>("answer_permission", { projectId, agentId, ...answer }),
  });
}
