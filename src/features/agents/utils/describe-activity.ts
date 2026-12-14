import type { LiveAgent } from "../types/live-agent";

/** `awayIn` names the project where the agent works while it has nothing to do in this one. */
export function describeActivity(live: LiveAgent | undefined, awayIn?: string): string {
  if (!live && awayIn) return `Trabalhando em ${awayIn}. Volta depois.`;
  if (!live) return "Livre";
  if (live.permissions.length > 0) return "Precisa da sua permissão";
  switch (live.activity.type) {
    case "idle":
      return "Livre";
    case "thinking":
      return "Pensando";
    case "usingTool":
      return live.activity.title || "Usando uma ferramenta";
    case "writingHandoff":
      return "Anotando para o próximo chat";
  }
}
