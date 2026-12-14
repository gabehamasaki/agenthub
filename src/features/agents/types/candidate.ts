import type { AgentInput } from "./agent";

/** Someone suggested for the team. `id` and `reportsTo` are valid only within the suggestion. */
export interface Candidate extends AgentInput {
  id: string;
  reason: string;
}
