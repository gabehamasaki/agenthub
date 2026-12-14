import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect } from "react";
import { callCommand } from "../../../lib/tauri";
import type { PlanLimit, PlanProvider } from "../types/plan";

const ALL_PLANS = ["plan-limits"];
const planKey = (provider: PlanProvider) => [...ALL_PLANS, provider];

export function usePlanLimits(provider: PlanProvider) {
  return useQuery({
    queryKey: planKey(provider),
    queryFn: () => callCommand<PlanLimit[]>("list_plan_limits", { provider }),
    staleTime: Infinity,
  });
}

/** Reads the limits again whenever a task ends, since it spent some of them. */
export function usePlanLimitEvents() {
  const queryClient = useQueryClient();

  useEffect(() => {
    const listening = listen<{ status: string }>("task-changed", ({ payload: { status } }) => {
      if (status === "queued" || status === "running") return;
      void queryClient.invalidateQueries({ queryKey: ALL_PLANS });
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient]);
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
