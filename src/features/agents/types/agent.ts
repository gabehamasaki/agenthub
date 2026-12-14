export type Outfit = "leader" | "dev" | "qa" | "designer";
export type Provider = "claude" | "antigravity";
export type Voice =
  | "cadu"
  | "cadu-high"
  | "faber"
  | "faber-high"
  | "jeff"
  | "jeff-low"
  | "edresson"
  | "edresson-high";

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
  /** Absent: the app picks one when the agent is hired. */
  voice?: Voice;
  reportsTo: string | null;
}

export interface Agent extends AgentInput {
  id: string;
  voice: Voice;
  /** `null` for the CEO, who works on every project. */
  teamId: string | null;
}

export const OUTFIT_LABELS: Record<Outfit, string> = {
  leader: "Terno",
  dev: "Moletom e fone",
  qa: "Jaleco e lupa",
  designer: "Boina",
};

export const VOICE_LABELS: Record<Voice, string> = {
  cadu: "Cadu",
  "cadu-high": "Cadu, mais aguda",
  faber: "Faber",
  "faber-high": "Faber, mais aguda",
  jeff: "Jeff",
  "jeff-low": "Jeff, mais grave",
  edresson: "Edresson",
  "edresson-high": "Edresson, mais aguda",
};

export const PROVIDER_LABELS: Record<Provider, string> = {
  claude: "Claude Code",
  antigravity: "Antigravity",
};
