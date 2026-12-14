import { useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { useListEvents } from "../../../lib/use-list-events";
import type { ContextUsage } from "../types/context-usage";

export const contextUsageKey = () => ["context-usage"];

/** How full each agent's current chat is. Agents without a chat are absent or unmeasured. */
export function useContextUsage() {
  useListEvents<ContextUsage>("context-changed", contextUsageKey);
  return useQuery({
    queryKey: contextUsageKey(),
    queryFn: () => callCommand<ContextUsage[]>("list_context_usage"),
    staleTime: Infinity,
  });
}
