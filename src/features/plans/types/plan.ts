export type PlanProvider = "claude" | "antigravity";

export interface PlanLimit {
  /** The models the limit covers; null when it covers the whole plan. */
  group: string | null;
  window: "fiveHours" | "weekly";
  usedPercent: number;
  resetsAt: string | null;
}
