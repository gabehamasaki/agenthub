import { useAvailableUpdate } from "../../updates/api/updates";
import type { Project } from "../api/projects";

export type ProjectActivity = "working" | "asking";

const ACTIVITY_LABELS: Record<ProjectActivity, string> = {
  working: "Trabalhando",
  asking: "Precisa da sua permissão",
};

interface ProjectRailProps {
  projects: Project[];
  selectedId: string | null;
  /** What is happening in each busy project, by id. */
  activity: ReadonlyMap<string, ProjectActivity>;
  onSelect: (projectId: string) => void;
  onAdd: () => void;
  isSettingsOpen: boolean;
  onToggleSettings: () => void;
}

/** From the first and the last word: the ones between them are often "de" or "do". */
function initials(name: string): string {
  const words = name.split(/[\s._-]+/).filter(Boolean);
  if (words.length < 2) return name.slice(0, 2);
  return (words[0][0] + words[words.length - 1][0]).toUpperCase();
}

const GEAR =
  "M5 0h2v2h1v1h2V2h1v1h-1v2h1v2h-1v2h1v1h-1v-1H8v1H7v2H5v-2H4V9H2v1H1V9h1V7H1V5h1V3H1V2h1v1h2V2h1zM5 4v4h2V4z";

export function ProjectRail({ projects, selectedId, activity, onSelect, onAdd, isSettingsOpen, onToggleSettings }: ProjectRailProps) {
  const hasUpdate = Boolean(useAvailableUpdate().data);

  return (
    <nav className="project-rail" aria-label="Projetos">
      {projects.map(({ id, name }) => {
        const current = activity.get(id);
        const label = current ? `${name}: ${ACTIVITY_LABELS[current]}` : name;
        return (
          <button
            key={id}
            type="button"
            className="button project-tile"
            aria-current={id === selectedId}
            aria-label={label}
            title={label}
            data-activity={current}
            onClick={() => onSelect(id)}
          >
            {initials(name)}
          </button>
        );
      })}
      <button type="button" className="add-project" aria-label="Novo projeto" title="Novo projeto" onClick={onAdd}>
        +
      </button>
      <button
        type="button"
        className="button settings-button"
        aria-label="Configurações"
        title="Configurações"
        aria-pressed={isSettingsOpen}
        data-update={hasUpdate || undefined}
        onClick={onToggleSettings}
      >
        <svg viewBox="0 0 12 12" width="24" height="24" shapeRendering="crispEdges" aria-hidden="true">
          <path d={GEAR} fill="currentColor" fillRule="evenodd" />
        </svg>
      </button>
    </nav>
  );
}
