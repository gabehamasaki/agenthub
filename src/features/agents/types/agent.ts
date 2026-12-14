export type Outfit = "leader" | "dev" | "qa" | "designer";
export type Provider = "claude" | "antigravity";

export interface ModelChoice {
  id: string;
  /** `null` uses the model's default level. */
  effort: string | null;
}

export interface AgentInput {
  name: string;
  roleTitle: string;
  instructions: string;
  outfit: Outfit;
  provider: Provider;
  /** `null` uses the model that the CLI is set to. */
  model: ModelChoice | null;
  reportsTo: string | null;
}

export interface Agent extends AgentInput {
  id: string;
  /** `null` for the CEO, who works on every project. */
  teamId: string | null;
}

export const OUTFIT_LABELS: Record<Outfit, string> = {
  leader: "Terno",
  dev: "Moletom e fone",
  qa: "Jaleco e lupa",
  designer: "Boina",
};

export const PROVIDER_LABELS: Record<Provider, string> = {
  claude: "Claude Code",
  antigravity: "Antigravity",
};
