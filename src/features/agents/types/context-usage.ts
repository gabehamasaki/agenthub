export interface ContextUsage {
  /** Identifies the agent in that project. */
  id: string;
  projectId: string;
  agentId: string;
  /** `null` in a new chat, before the CLI measures it. */
  usedTokens: number | null;
  /** Depends on the context window of the model. */
  limitTokens: number | null;
}
