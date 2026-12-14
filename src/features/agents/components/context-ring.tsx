import type { ContextUsage } from "../types/context-usage";

interface ContextRingProps {
  /** Absent before the agent opens the first chat. */
  usage?: ContextUsage;
}

const RADIUS = 13;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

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

  return (
    <svg className="context-ring" viewBox="0 0 34 34" role="img" aria-label={description}>
      <title>{description}</title>
      <circle className="track" cx="17" cy="17" r={RADIUS} />
      <circle
        className={share > 1 ? "used over" : "used"}
        cx="17"
        cy="17"
        r={RADIUS}
        strokeDasharray={`${Math.min(share, 1) * CIRCUMFERENCE} ${CIRCUMFERENCE}`}
        transform="rotate(-90 17 17)"
      />
    </svg>
  );
}
