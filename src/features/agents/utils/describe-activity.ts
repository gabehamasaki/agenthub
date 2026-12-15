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
    case "resting":
      return "Descansando até o próximo chat";
    case "waitingForLimit":
      return `Limite esgotado. Tenta ${describeRetry(live.activity.retryAtMs)}`;
  }
}

/** "às 15:30", or "dia 16/12 às 09:00" when it is not today. */
export function describeRetry(retryAtMs: number, now = new Date()): string {
  const retryAt = new Date(retryAtMs);
  const time = retryAt.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  if (retryAt.toDateString() === now.toDateString()) return `às ${time}`;
  const day = retryAt.toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" });
  return `dia ${day} às ${time}`;
}
