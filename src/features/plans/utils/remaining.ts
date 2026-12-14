import type { PlanLimit } from "../types/plan";

export const remainingPercent = (limit: PlanLimit) => Math.max(0, Math.round(100 - limit.usedPercent));

/**
 * How much the user can still spend in a CLI, or null when it informs no limits. Within a group
 * of models the tightest window rules; between groups, the user can switch to the freest one.
 */
export function remainingInPlan(limits: PlanLimit[]): number | null {
  if (limits.length === 0) return null;
  const groups = new Set(limits.map((limit) => limit.group));
  const tightest = [...groups].map((group) =>
    Math.min(...limits.filter((limit) => limit.group === group).map(remainingPercent)),
  );
  return Math.max(...tightest);
}
