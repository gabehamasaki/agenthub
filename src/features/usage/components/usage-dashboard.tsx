import { Notice } from "hamasakis-ui/notice";
import { ToggleGroup } from "hamasakis-ui/toggle";
import { Window } from "hamasakis-ui/window";
import { useState } from "react";
import { useDailySpends } from "../api/daily-spends";
import {
  formatCost,
  formatTokens,
  localDay,
  type Tally,
  tallyBy,
  tallyByDay,
  total,
} from "../utils/summarize";

const PERIODS = [
  { value: "7", label: "7 dias" },
  { value: "30", label: "30 dias" },
  { value: "all", label: "Tudo" },
];

function Breakdown({ title, tallies }: { title: string; tallies: Tally[] }) {
  const biggest = Math.max(1, ...tallies.map(({ tokens }) => tokens));
  return (
    <Window title={title} className="usage-breakdown shrink-0">
      <ul>
        {tallies.map((tally) => (
          <li key={tally.key}>
            <span className="usage-name" title={tally.label}>
              {tally.label}
            </span>
            <span className="usage-bar" aria-hidden>
              <i style={{ width: `${(tally.tokens / biggest) * 100}%` }} />
            </span>
            <span className="usage-figures">
              {formatTokens(tally.tokens)} tokens
              {tally.unpricedTokens < tally.tokens && <> · {formatCost(tally.costMicros)}</>}
            </span>
          </li>
        ))}
      </ul>
    </Window>
  );
}

function DailyBars({ days }: { days: Tally[] }) {
  const biggest = Math.max(1, ...days.map(({ tokens }) => tokens));
  return (
    <Window title="Por dia" className="shrink-0">
      <div className="usage-days" role="img" aria-label="Tokens gastos por dia">
        {days.map((day) => (
          <span
            key={day.key}
            className="usage-day"
            title={`${day.key}: ${formatTokens(day.tokens)} tokens · ${formatCost(day.costMicros)}`}
          >
            <i style={{ height: `${(day.tokens / biggest) * 100}%` }} data-empty={day.tokens === 0} />
          </span>
        ))}
      </div>
      <p className="usage-axis">
        <span>{days[0]?.key}</span>
        <span>{days.at(-1)?.key}</span>
      </p>
    </Window>
  );
}

/** What the agents spent, by day, project, agent and model. */
export function UsageDashboard() {
  const [days, setDays] = useState<number | null>(7);
  const spends = useDailySpends(days);
  const data = spends.data ?? [];
  const sum = total(data);
  const firstDay = days === null ? (data[0]?.day ?? localDay(0)) : localDay(days - 1);

  return (
    <main className="stage-scroll usage">
      <header className="usage-bar-top">
        <h1>Uso</h1>
        <ToggleGroup
          options={PERIODS}
          value={days === null ? "all" : String(days)}
          onValueChange={(value) => setDays(value === "all" ? null : Number(value))}
        />
      </header>
      {spends.error && <Notice variant="error">{spends.error.message}</Notice>}
      {spends.data?.length === 0 && (
        <p className="usage-empty">
          Ainda não há uso neste período. Os tokens aparecem aqui depois que um guaxinim trabalhar.
        </p>
      )}
      {data.length > 0 && (
        <>
          <section className="usage-tiles">
            <p>
              <strong>{formatTokens(sum.tokens)}</strong> tokens
            </p>
            <p>
              <strong>{formatCost(sum.costMicros)}</strong> estimado
            </p>
          </section>
          <p className="usage-note">
            Estimativa a preço de API, por tokens. Quem usa assinatura não paga esse valor.
            {sum.unpricedTokens > 0 &&
              ` ${formatTokens(sum.unpricedTokens)} tokens de modelos sem preço conhecido ficam fora do custo.`}
          </p>
          <DailyBars days={tallyByDay(data, firstDay, localDay(0))} />
          <div className="usage-grid">
            <Breakdown
              title="Por modelo"
              tallies={tallyBy(data, ({ model }) => model, ({ model }) => model)}
            />
            <Breakdown
              title="Por guaxinim"
              tallies={tallyBy(data, ({ agentId }) => agentId, ({ agentName }) => agentName)}
            />
            <Breakdown
              title="Por projeto"
              tallies={tallyBy(data, ({ projectId }) => projectId, ({ projectName }) => projectName)}
            />
          </div>
        </>
      )}
    </main>
  );
}
