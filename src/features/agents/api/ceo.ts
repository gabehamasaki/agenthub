import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import type { Agent, AgentInput } from "../types/agent";
import { agentsKey } from "./agents";

/** `null` until the user creates the CEO, who belongs to the company and to no team. */
export function useCeo() {
  return useQuery({
    queryKey: agentsKey(null),
    queryFn: () => callCommand<Agent | null>("find_ceo"),
  });
}

export function useCreateCeo() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (ceo: Pick<AgentInput, "name" | "provider" | "model">) =>
      callCommand<Agent>("create_ceo", ceo),
    onSuccess: (ceo) => queryClient.setQueryData(agentsKey(null), ceo),
  });
}
