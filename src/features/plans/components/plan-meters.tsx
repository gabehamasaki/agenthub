import { hasErrorCode } from "../../../lib/tauri";
import { usePlanLimitEvents, usePlanLimits } from "../api/plans";
import type { PlanProvider } from "../types/plan";
import { remainingInPlan } from "../utils/remaining";
import { Meter } from "./meter";
import { PlanUsage } from "./plan-usage";

const DETAILS_ID = "plan-details";

/** What is left of each plan, always in sight. Clicking shows every limit and the login. */
export function PlanMeters() {
  usePlanLimitEvents();
  return (
    <>
      <button type="button" className="plan-meters" popoverTarget={DETAILS_ID} title="Ver os limites">
        <PlanMeter provider="claude" name="Claude" />
        <PlanMeter provider="antigravity" name="Antigravity" />
      </button>
      <section id={DETAILS_ID} popover="auto" className="window popover plans" aria-label="Planos">
        <h2 className="window-title">Planos</h2>
        <PlanUsage provider="claude" name="Claude Code" />
        <PlanUsage provider="antigravity" name="Antigravity" />
      </section>
    </>
  );
}

function PlanMeter({ provider, name }: { provider: PlanProvider; name: string }) {
  const limits = usePlanLimits(provider);
  const remaining = limits.data ? remainingInPlan(limits.data) : null;

  return (
    <span className="plan-meter" data-provider={provider}>
      {name}
      {limits.error && (
        <strong>{hasErrorCode(limits.error, "loginRequired") ? "Entrar" : "Sem leitura"}</strong>
      )}
      {!limits.error && limits.isPending && <span>Lendo…</span>}
      {!limits.error && limits.data && remaining === null && <span>Sem limite</span>}
      {!limits.error && remaining !== null && (
        <Meter percent={remaining} label={`${remaining}% livre`} />
      )}
    </span>
  );
}
