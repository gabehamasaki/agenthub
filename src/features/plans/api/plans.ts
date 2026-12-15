import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect } from "react";
import { callCommand, hasErrorCode } from "../../../lib/tauri";
import type { PlanLimit, PlanProvider } from "../types/plan";

const ALL_PLANS = ["plan-limits"];
const PROVIDERS: PlanProvider[] = ["claude", "antigravity"];
/** Claude answers from a connection that stays open. Each Antigravity reading starts a process. */
const READING_INTERVAL: Record<PlanProvider, number> = { claude: 5_000, antigravity: 30_000 };

/** Reading again fixes neither of these. */
const NEEDS_THE_USER = ["loginRequired", "programNotFound"];

const planKey = (provider: PlanProvider) => [...ALL_PLANS, provider];

/** `fresh` makes the CLI answer with the current numbers, not the ones it kept for a minute. */
const readLimits = (provider: PlanProvider, fresh = false) =>
  callCommand<PlanLimit[]>("list_plan_limits", { provider, fresh });

export function usePlanLimits(provider: PlanProvider) {
  return useQuery({
    queryKey: planKey(provider),
    queryFn: () => readLimits(provider),
    staleTime: Infinity,
    refetchInterval: ({ state }) =>
      !NEEDS_THE_USER.some((code) => hasErrorCode(state.error, code)) && READING_INTERVAL[provider],
  });
}

/** Whether the user can work with each CLI. A failed reading does not keep it from working. */
export function usePlanAccess(): Record<PlanProvider, boolean> {
  const claude = usePlanLimits("claude");
  const antigravity = usePlanLimits("antigravity");
  const hasAccess = ({ isPending, error }: typeof claude) =>
    !isPending && !NEEDS_THE_USER.some((code) => hasErrorCode(error, code));
  return { claude: hasAccess(claude), antigravity: hasAccess(antigravity) };
}

/** The CLIs the user can work with. Until one is connected, all of them, so there is something to choose. */
export function useConnectedProviders(): PlanProvider[] {
  const access = usePlanAccess();
  const connected = (Object.keys(access) as PlanProvider[]).filter((provider) => access[provider]);
  return connected.length > 0 ? connected : ["claude", "antigravity"];
}

/** Reads the limits again, fresh, whenever a task ends, since it spent some of them. */
export function usePlanLimitEvents() {
  const queryClient = useQueryClient();
  useEffect(() => {
    const listening = listen<{ status: string }>("task-changed", ({ payload: { status } }) => {
      if (status === "queued" || status === "running") return;
      for (const provider of PROVIDERS) {
        // A reading that fails keeps the numbers on screen; the regular readings try again.
        queryClient
          .fetchQuery({ queryKey: planKey(provider), queryFn: () => readLimits(provider, true), staleTime: 0 })
          .catch(() => undefined);
      }
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient]);
}

/** The button of the plan card: also fresh, since the user is asking because the number looks old. */
export function useReadLimitsFresh(provider: PlanProvider) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => readLimits(provider, true),
    onSuccess: (limits) => queryClient.setQueryData(planKey(provider), limits),
  });
}

/** Takes minutes, since both CLIs are large downloads. */
export function useInstallCli(provider: PlanProvider) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<null>("install_cli", { provider }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: planKey(provider) }),
  });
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
