import { hasErrorCode } from "../../../lib/tauri";
import { usePlanLimits } from "../api/plans";
import type { PlanLimit, PlanProvider } from "../types/plan";
import { PlanLogin } from "./plan-login";

const WINDOW_LABELS = { fiveHours: "5 horas", weekly: "Semanal" };

function describeReset(resetsAt: string): string {
  const date = new Date(resetsAt);
  const time = date.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  if (date.toDateString() === new Date().toDateString()) return `Renova às ${time}`;
  const day = date.toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" });
  return `Renova em ${day} às ${time}`;
}

export function PlanUsage({ provider, name }: { provider: PlanProvider; name: string }) {
  const limits = usePlanLimits(provider);
  const isLoggedOut = hasErrorCode(limits.error, "loginRequired");
  const groups = [...new Set(limits.data?.map((limit) => limit.group))];

  return (
    <section className="plan" data-provider={provider}>
      <header>
        <h3>{name}</h3>
        <button
          type="button"
          className="refresh"
          disabled={limits.isFetching}
          onClick={() => void limits.refetch()}
        >
          {limits.isFetching ? "Lendo…" : "Atualizar"}
        </button>
      </header>
      {limits.error && <p className="error">{limits.error.message}</p>}
      {isLoggedOut && <PlanLogin provider={provider} />}
      {limits.data?.length === 0 && <p>A CLI não informou nenhum limite para esta conta.</p>}
      {!limits.error &&
        groups.map((group) => (
          <div key={group} className="plan-group">
            {group && <p>{group}</p>}
            {limits.data
              ?.filter((limit) => limit.group === group)
              .map((limit) => (
                <LimitBar
                  key={limit.window}
                  limit={limit}
                  showsRemaining={provider === "antigravity"}
                />
              ))}
          </div>
        ))}
    </section>
  );
}

interface LimitBarProps {
  limit: PlanLimit;
  /** Each CLI counts its own way: Claude what was spent, Antigravity what is left. */
  showsRemaining: boolean;
}

function LimitBar({ limit, showsRemaining }: LimitBarProps) {
  const percent = Math.round(showsRemaining ? 100 - limit.usedPercent : limit.usedPercent);
  return (
    <label className="limit" data-spent={limit.usedPercent >= 100}>
      <span>{WINDOW_LABELS[limit.window]}</span>
      <span className="share">
        {percent}% {showsRemaining ? "disponível" : "usado"}
      </span>
      <progress max={100} value={percent} />
      {limit.resetsAt && <small>{describeReset(limit.resetsAt)}</small>}
    </label>
  );
}
