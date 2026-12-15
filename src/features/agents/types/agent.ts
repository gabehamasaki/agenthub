export type Provider = "claude" | "antigravity";
export type Gender = "female" | "male";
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
  /** The part of the team, such as "Engenharia". `null` outside any area. */
  area: string | null;
  instructions: string;
  provider: Provider;
  /** `null` uses the model that the CLI is set to. */
  model: ModelChoice | null;
  /** Absent, as the voice: the app picks one when the agent is hired. */
  outfit?: string;
  voice?: Voice;
  /** Absent for a new agent: the app guesses it from the name. */
  gender?: Gender;
  reportsTo: string | null;
}

export interface Agent extends AgentInput {
  id: string;
  outfit: string;
  voice: Voice;
  gender: Gender;
  /** `null` for the CEO, who works on every project. */
  teamId: string | null;
}

/** The characters that the costumes nod to. The outfit, and its sprite, is the name in lower case. */
export const CAST: Record<string, string[]> = {
  "The Office": ["Michael", "Dwight", "Jim", "Pam", "Angela", "Kevin", "Stanley"],
  Friends: ["Rachel", "Monica", "Phoebe", "Joey", "Chandler", "Ross"],
  "How I Met Your Mother": ["Ted", "Barney", "Robin", "Lily", "Marshall"],
  "Brooklyn Nine-Nine": ["Jake", "Amy", "Rosa", "Holt", "Terry", "Charles", "Gina"],
};

export const GENDER_LABELS: Record<Gender, string> = {
  female: "Feminino",
  male: "Masculino",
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
