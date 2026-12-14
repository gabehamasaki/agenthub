import { usePlanLimitEvents } from "../api/plans";
import { PlanUsage } from "./plan-usage";

export function PlansPanel() {
  usePlanLimitEvents();
  return (
    <section className="window plans">
      <h2 className="window-title">Planos</h2>
      <PlanUsage provider="claude" name="Claude Code" />
      <PlanUsage provider="antigravity" name="Antigravity" />
    </section>
  );
}
