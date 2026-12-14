import type { Project } from "../api/projects";
import { useTeams } from "../api/teams";
import { ProjectTeam } from "./project-team";

const DETAILS_ID = "project-details";

/** The project on screen. Clicking shows its folder and lets the user change the team. */
export function ProjectHeading({ project }: { project: Project }) {
  const teams = useTeams();
  const team = teams.data?.find(({ id }) => id === project.teamId);

  return (
    <>
      <button type="button" className="project-heading" popoverTarget={DETAILS_ID} title="Ver pasta e time">
        <strong>{project.name}</strong>
        <span>{team ? `Time ${team.name}` : project.path}</span>
      </button>
      <section id={DETAILS_ID} popover="auto" className="window popover project-details" aria-label="Projeto">
        <h2 className="window-title">{project.name}</h2>
        <p className="path">{project.path}</p>
        <ProjectTeam key={project.id} project={project} />
      </section>
    </>
  );
}
