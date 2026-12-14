import type { AgentInput } from "./agent";

/** Someone suggested for the team. `reportsTo` is another candidate or someone in the team. */
export interface Candidate extends AgentInput {
  id: string;
  reason: string;
}
