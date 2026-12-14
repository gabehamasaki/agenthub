interface ContextRingProps {
  usedTokens: number;
  limitTokens: number;
}

const RADIUS = 13;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

const inThousands = (tokens: number) => Math.round(tokens / 1000);

export function ContextRing({ usedTokens, limitTokens }: ContextRingProps) {
  const share = usedTokens / limitTokens;
  const description =
    usedTokens === 0
      ? `Chat novo. Limite de ${inThousands(limitTokens)} mil tokens.`
      : `Contexto: ${inThousands(usedTokens)} de ${inThousands(limitTokens)} mil tokens`;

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
