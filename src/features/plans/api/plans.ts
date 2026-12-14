import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { openUrl } from "@tauri-apps/plugin-opener";
import { callCommand, hasErrorCode } from "../../../lib/tauri";
import { useRefetchAfterTask } from "../../../lib/use-refetch-after-task";
import type { PlanLimit, PlanProvider } from "../types/plan";

const ALL_PLANS = ["plan-limits"];
/** Claude answers from a connection that stays open. Each Antigravity reading starts a process. */
const READING_INTERVAL: Record<PlanProvider, number> = { claude: 5_000, antigravity: 30_000 };

/** Reading again fixes neither of these. */
const NEEDS_THE_USER = ["loginRequired", "programNotFound"];

const planKey = (provider: PlanProvider) => [...ALL_PLANS, provider];

export function usePlanLimits(provider: PlanProvider) {
  return useQuery({
    queryKey: planKey(provider),
    queryFn: () => callCommand<PlanLimit[]>("list_plan_limits", { provider }),
    staleTime: Infinity,
    refetchInterval: ({ state }) =>
      !NEEDS_THE_USER.some((code) => hasErrorCode(state.error, code)) && READING_INTERVAL[provider],
  });
}

/** Reads the limits again whenever a task ends, since it spent some of them. */
export function usePlanLimitEvents() {
  useRefetchAfterTask(ALL_PLANS);
}

/** Opens the CLI's login page in the browser and resolves to its link. */
export function useStartLogin(provider: PlanProvider) {
  return useMutation({
    mutationFn: async () => {
      const link = await callCommand<string>("start_login", { provider });
      // Without a browser to open, the user can still copy the link.
      await openUrl(link).catch(console.error);
      return link;
    },
  });
}

export function useFinishLogin(provider: PlanProvider) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (code: string) => callCommand<null>("finish_login", { provider, code }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: planKey(provider) }),
  });
}
