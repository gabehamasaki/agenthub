const BLOCKS = 10;

/** Any amount left lights at least one block: an empty meter means that nothing is left. */
export function Meter({ percent, label }: { percent: number; label: string }) {
  const lit = Math.ceil((percent / 100) * BLOCKS);
  return (
    <span className="meter" role="img" aria-label={label}>
      {Array.from({ length: BLOCKS }, (_, index) => (
        <i key={index} data-lit={index < lit} />
      ))}
    </span>
  );
}
