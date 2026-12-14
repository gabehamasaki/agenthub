import type { AgentInput } from "./agent";

/** Someone suggested for the team. `reportsTo` is another candidate or someone in the team. */
/** Who the CEO wants to hire. With `newTeam`, they form that team and take over the project. */
export interface Proposal {
  newTeam: string | null;
  candidates: Candidate[];
}

export interface Candidate extends AgentInput {
  id: string;
  reason: string;
}
