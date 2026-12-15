import { ProviderIcon } from "../../../components/provider-icon";
import { hasErrorCode } from "../../../lib/tauri";
import { usePlanLimits, useReadLimitsFresh } from "../api/plans";
import type { PlanLimit, PlanProvider } from "../types/plan";
import { remainingPercent } from "../utils/remaining";
import { Meter } from "./meter";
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
  const readFresh = useReadLimitsFresh(provider);
  const isLoggedOut = hasErrorCode(limits.error, "loginRequired");
  const groups = [...new Set(limits.data?.map((limit) => limit.group))];

  return (
    <section className="plan" data-provider={provider}>
      <header>
        <h3>
          <ProviderIcon provider={provider} label={name} />
        </h3>
        {limits.dataUpdatedAt > 0 && !limits.error && (
          <small>Lido às {new Date(limits.dataUpdatedAt).toLocaleTimeString("pt-BR")}</small>
        )}
        <button
          type="button"
          className="refresh"
          disabled={limits.isFetching || readFresh.isPending}
          onClick={() => readFresh.mutate()}
        >
          {limits.isFetching || readFresh.isPending ? "Lendo…" : "Ler de novo"}
        </button>
      </header>
      {limits.error && <p className="error">{limits.error.message}</p>}
      {readFresh.error && <p className="error">{readFresh.error.message}</p>}
      {isLoggedOut && <PlanLogin provider={provider} />}
      {limits.data?.length === 0 && <p>A CLI não informou nenhum limite para esta conta.</p>}
      {!limits.error &&
        groups.map((group) => (
          <div key={group} className="plan-group">
            {group && <p>{group}</p>}
            {limits.data
              ?.filter((limit) => limit.group === group)
              .map((limit) => <LimitBar key={limit.window} limit={limit} />)}
          </div>
        ))}
    </section>
  );
}

function LimitBar({ limit }: { limit: PlanLimit }) {
  const percent = remainingPercent(limit);
  return (
    <div className="limit" data-spent={percent === 0}>
      <span>{WINDOW_LABELS[limit.window]}</span>
      <span className="share">{percent}% livre</span>
      <Meter percent={percent} label={`${percent}% livre`} />
      {limit.resetsAt && <small>{describeReset(limit.resetsAt)}</small>}
    </div>
  );
}
