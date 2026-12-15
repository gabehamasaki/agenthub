import { useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import type { Entry, Task } from "../types/conversation";

/** A task of the cycle, with who did it and everything they did in it. */
export type ReportedTask = Task & {
  /** `null` when the agent left the team. */
  agentName: string | null;
  roleTitle: string | null;
  entries: Entry[];
  /** Estimated, in millionths of a dollar. `null` when nothing was spent or a model has no price. */
  costMicros: number | null;
};

export const cycleReportKey = (taskId: string) => ["cycle-report", taskId];

/** The user's task first, then each delegated task followed by what it delegated. */
export const readCycleReport = (taskId: string) =>
  callCommand<ReportedTask[]>("cycle_report", { taskId });

export function useCycleReport(taskId: string) {
  return useQuery({ queryKey: cycleReportKey(taskId), queryFn: () => readCycleReport(taskId) });
}
