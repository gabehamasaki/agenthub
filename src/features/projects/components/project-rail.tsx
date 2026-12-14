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
}

/** From the first and the last word: the ones between them are often "de" or "do". */
function initials(name: string): string {
  const words = name.split(/[\s._-]+/).filter(Boolean);
  if (words.length < 2) return name.slice(0, 2);
  return (words[0][0] + words[words.length - 1][0]).toUpperCase();
}

export function ProjectRail({ projects, selectedId, activity, onSelect, onAdd }: ProjectRailProps) {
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
    </nav>
  );
}
