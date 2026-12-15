import { useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { useRefetchAfterTask } from "../../../lib/use-refetch-after-task";
import type { DailySpend } from "../types/daily-spend";

const ALL_SPENDS = ["daily-spends"];

/** `days` counts back from now; `null` reads everything. `refetchMs` keeps it fresh while a turn runs. */
export function useDailySpends(days: number | null, refetchMs?: number) {
  useRefetchAfterTask(ALL_SPENDS);
  return useQuery({
    queryKey: [...ALL_SPENDS, days],
    refetchInterval: refetchMs,
    queryFn: () =>
      callCommand<DailySpend[]>("list_daily_spends", {
        days,
        utcOffsetMinutes: -new Date().getTimezoneOffset(),
      }),
  });
}
