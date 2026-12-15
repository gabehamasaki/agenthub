import { useQuery } from "@tanstack/react-query";
import { useListEvents } from "../../../lib/use-list-events";
import type { SessionCost } from "../types/session-cost";

const sessionCostKey = () => ["session-cost"];

/** What each agent's current chat has cost, as the CLI reports it while the agent works. Nothing is stored. */
export function useSessionCost() {
  useListEvents<SessionCost>("session-cost-changed", sessionCostKey);
  return useQuery<SessionCost[]>({
    queryKey: sessionCostKey(),
    queryFn: async () => [],
    staleTime: Infinity,
  });
}
