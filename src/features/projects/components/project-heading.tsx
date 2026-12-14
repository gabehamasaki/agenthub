import type { Project } from "../api/projects";
import { useTeams } from "../api/teams";
import { ProjectBrief } from "./project-brief";
import { ProjectTeam } from "./project-team";
import { TrustToggle } from "./trust-toggle";

const DETAILS_ID = "project-details";

/** The project on screen. Clicking shows its folder, its description and its team. */
export function ProjectHeading({ project }: { project: Project }) {
  const teams = useTeams();
  const team = teams.data?.find(({ id }) => id === project.teamId);

  return (
    <>
      <button type="button" className="project-heading" popoverTarget={DETAILS_ID} title="Ver descrição, pasta e time">
        <strong>{project.name}</strong>
        <span>{team ? `Time ${team.name}` : project.path}</span>
        {project.allowsEverything && <span className="trust-mark">Permite tudo sem perguntar</span>}
      </button>
      <section id={DETAILS_ID} popover="auto" className="window popover project-details" aria-label="Projeto">
        <h2 className="window-title">{project.name}</h2>
        <p className="path">{project.path}</p>
        <ProjectBrief project={project} />
        <TrustToggle key={`trust-${project.id}`} project={project} />
        <ProjectTeam key={project.id} project={project} />
      </section>
    </>
  );
}
