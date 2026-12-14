import type { LiveAgent } from "../types/live-agent";

export function describeActivity(live: LiveAgent | undefined): string {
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
