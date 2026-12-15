type Provider = "claude" | "antigravity";

/** 12×12 pixel marks that stand for each CLI where its name would take too much room. */
const PATHS: Record<Provider, string> = {
  claude: "M5 0h2v1H5zM1 1h1v1H1zM5 1h2v1H5zM10 1h1v1H10zM2 2h1v1H2zM5 2h2v1H5zM9 2h1v1H9zM3 3h1v1H3zM5 3h2v1H5zM8 3h1v1H8zM4 4h4v1H4zM0 5h12v1H0zM0 6h12v1H0zM4 7h4v1H4zM3 8h1v1H3zM5 8h2v1H5zM8 8h1v1H8zM2 9h1v1H2zM5 9h2v1H5zM9 9h1v1H9zM1 10h1v1H1zM5 10h2v1H5zM10 10h1v1H10zM5 11h2v1H5z",
  antigravity: "M5 0h2v1H5zM4 1h4v1H4zM4 2h4v1H4zM3 3h2v1H3zM7 3h2v1H7zM3 4h2v1H3zM7 4h2v1H7zM2 5h2v1H2zM8 5h2v1H8zM2 6h2v1H2zM8 6h2v1H8zM1 7h2v1H1zM9 7h2v1H9zM1 8h10v1H1zM0 9h2v1H0zM10 9h2v1H10zM0 10h2v1H0zM10 10h2v1H10zM0 11h2v1H0zM10 11h2v1H10z",
};

/** The name stays as tooltip and accessible label. */
export function ProviderIcon({ provider, label }: { provider: Provider; label: string }) {
  return (
    <svg
      className="provider-icon"
      data-provider={provider}
      viewBox="0 0 12 12"
      shapeRendering="crispEdges"
      role="img"
      aria-label={label}
    >
      <title>{label}</title>
      <path d={PATHS[provider]} fill="currentColor" />
    </svg>
  );
}
