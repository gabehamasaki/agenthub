import { RingMeter } from "hamasakis-ui/meter";
import type { ContextUsage } from "../types/context-usage";

interface ContextRingProps {
  /** Absent before the agent opens the first chat. */
  usage?: ContextUsage;
}

const inThousands = (tokens: number) => Math.round(tokens / 1000);

/** From 0 to 1, or more when a long task went over the limit. */
export const contextShare = (usage?: ContextUsage) =>
  usage?.usedTokens && usage.limitTokens ? usage.usedTokens / usage.limitTokens : 0;

export function ContextRing({ usage }: ContextRingProps) {
  const share = contextShare(usage);
  const description =
    !usage?.usedTokens || !usage.limitTokens
      ? "Chat novo"
      : `Contexto: ${inThousands(usage.usedTokens)} de ${inThousands(usage.limitTokens)} mil tokens`;

  return <RingMeter className="context-ring" share={share} label={description} />;
}
