import { ProviderIcon } from "../../../components/provider-icon";
import { hasErrorCode } from "../../../lib/tauri";
import { usePlanAccess, usePlanLimitEvents, usePlanLimits } from "../api/plans";
import type { PlanProvider } from "../types/plan";
import { remainingInPlan } from "../utils/remaining";
import { BlockMeter } from "hamasakis-ui/meter";
import { PlanUsage } from "./plan-usage";

const DETAILS_ID = "plan-details";

/** What is left of each plan, always in sight. Clicking shows every limit and the login. */
export function PlanMeters() {
  usePlanLimitEvents();
  const access = usePlanAccess();
  // Who uses only one CLI does not need the other in sight. Clicking still shows both.
  const hasOnlyClaude = access.claude && !access.antigravity;
  const hasOnlyAntigravity = access.antigravity && !access.claude;
  return (
    <>
      <button type="button" className="plan-meters" popoverTarget={DETAILS_ID} title="Ver os limites">
        {!hasOnlyAntigravity && <PlanMeter provider="claude" name="Claude Code" />}
        {!hasOnlyClaude && <PlanMeter provider="antigravity" name="Antigravity" />}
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
      <ProviderIcon provider={provider} label={name} />
      {limits.error && (
        <strong>{hasErrorCode(limits.error, "loginRequired") ? "Entrar" : "Sem leitura"}</strong>
      )}
      {!limits.error && limits.isPending && <span>Lendo…</span>}
      {!limits.error && limits.data && remaining === null && <span>Sem limite</span>}
      {!limits.error && remaining !== null && (
        <BlockMeter className="meter gap-px [&>i]:h-2 [&>i]:w-1" percent={remaining} label={`${remaining}% livre`} />
      )}
    </span>
  );
}
