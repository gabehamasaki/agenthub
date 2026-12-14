export interface ContextUsage {
  /** Identifies the agent in that project. */
  id: string;
  projectId: string;
  agentId: string;
  usedTokens: number | null;
}
