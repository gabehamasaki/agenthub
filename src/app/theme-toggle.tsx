import { useTheme } from "./theme";

const MOON = "M5 1h3v1H7v1H6v4h1v1h1v1h3v1h-1v1H4v-1H3V9H2V4h1V3h1V2h1z";
const SUN =
  "M4 3h4v1h1v4H8v1H4V8H3V4h1zM5 0h2v2H5zM5 10h2v2H5zM0 5h2v2H0zM10 5h2v2h-2zM1 1h2v2H1zM9 1h2v2H9zM1 9h2v2H1zM9 9h2v2H9z";

export function ThemeToggle() {
  const [theme, setTheme] = useTheme();
  const isDark = theme === "dark";
  const label = isDark ? "Mudar para o tema claro" : "Mudar para o tema escuro";

  return (
    <button
      type="button"
      className="button theme-toggle"
      aria-label={label}
      title={label}
      onClick={() => setTheme(isDark ? "light" : "dark")}
    >
      <svg viewBox="0 0 12 12" width="24" height="24" shapeRendering="crispEdges" aria-hidden="true">
        <path d={isDark ? SUN : MOON} fill="currentColor" />
      </svg>
    </button>
  );
}
