import type { DailySpend } from "../types/daily-spend.ts";

export interface Tally {
  key: string;
  label: string;
  tokens: number;
  costMicros: number;
  /** Tokens of models without a known price, left out of `costMicros`. */
  unpricedTokens: number;
}

export const totalTokens = (spend: DailySpend) =>
  spend.inputTokens + spend.outputTokens + spend.cacheReadTokens + spend.cacheWriteTokens;

function emptyTally(key: string, label: string): Tally {
  return { key, label, tokens: 0, costMicros: 0, unpricedTokens: 0 };
}

function add(tally: Tally, spend: DailySpend) {
  const tokens = totalTokens(spend);
  tally.tokens += tokens;
  if (spend.estimatedCostMicros === null) {
    tally.unpricedTokens += tokens;
    return;
  }
  tally.costMicros += spend.estimatedCostMicros;
}

export function total(spends: DailySpend[]): Tally {
  const tally = emptyTally("total", "Total");
  spends.forEach((spend) => add(tally, spend));
  return tally;
}

/** Biggest cost first, then most tokens. */
export function tallyBy(
  spends: DailySpend[],
  keyOf: (spend: DailySpend) => string,
  labelOf: (spend: DailySpend) => string,
): Tally[] {
  const tallies = new Map<string, Tally>();
  for (const spend of spends) {
    const key = keyOf(spend);
    const tally = tallies.get(key) ?? emptyTally(key, labelOf(spend));
    add(tally, spend);
    tallies.set(key, tally);
  }
  return [...tallies.values()].sort((a, b) => b.costMicros - a.costMicros || b.tokens - a.tokens);
}

const addDay = (day: string) => {
  const date = new Date(`${day}T00:00:00Z`);
  date.setUTCDate(date.getUTCDate() + 1);
  return date.toISOString().slice(0, 10);
};

/** One tally per day from `firstDay` to `lastDay`, days without spending included. */
export function tallyByDay(spends: DailySpend[], firstDay: string, lastDay: string): Tally[] {
  const byDay = new Map(tallyBy(spends, ({ day }) => day, ({ day }) => day).map((tally) => [tally.key, tally]));
  const days: Tally[] = [];
  for (let day = firstDay; day <= lastDay; day = addDay(day)) {
    days.push(byDay.get(day) ?? emptyTally(day, day));
  }
  return days;
}

/** `YYYY-MM-DD` of the user's own day, `daysAgo` days before today. */
export function localDay(daysAgo: number, now = new Date()): string {
  const date = new Date(now.getFullYear(), now.getMonth(), now.getDate() - daysAgo);
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${date.getFullYear()}-${month}-${day}`;
}

const tokenFormat = new Intl.NumberFormat("pt-BR", { notation: "compact", maximumFractionDigits: 1 });
const costFormat = new Intl.NumberFormat("pt-BR", { style: "currency", currency: "USD" });

export const formatTokens = (tokens: number) => tokenFormat.format(tokens);

export function formatCost(micros: number): string {
  if (micros > 0 && micros < 10_000) return `< ${costFormat.format(0.01)}`;
  return costFormat.format(micros / 1_000_000);
}
