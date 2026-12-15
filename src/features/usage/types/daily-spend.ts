/** What one agent spent on one model, in one project and one local day. */
export interface DailySpend {
  /** `YYYY-MM-DD` in the user's time zone. */
  day: string;
  projectId: string;
  projectName: string;
  agentId: string;
  agentName: string;
  model: string;
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens: number;
  cacheWriteTokens: number;
  /** Millionths of a dollar at API prices; `null` for a model without a known price. */
  estimatedCostMicros: number | null;
}
