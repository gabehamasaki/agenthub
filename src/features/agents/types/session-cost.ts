export interface SessionCost {
  /** Identifies the agent in that project. */
  id: string;
  projectId: string;
  agentId: string;
  /** Millionths of a dollar, for the whole chat so far. */
  costMicros: number;
}
