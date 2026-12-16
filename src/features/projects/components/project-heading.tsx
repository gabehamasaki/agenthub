import { Notice } from "hamasakis-ui/notice";
import { type GitStatus, useProjectGit } from "../api/git";
import type { Project } from "../api/projects";
import { useTeams } from "../api/teams";
import { ProjectBrief } from "./project-brief";
import { ProjectTeam } from "./project-team";
import { CostCap } from "./cost-cap";
import { CeoUpdates } from "./ceo-updates";
import { IdleRenewal } from "./idle-renewal";
import { ResumeAfterLimit } from "./resume-after-limit";
import { TrustToggle } from "./trust-toggle";

const DETAILS_ID = "project-details";

/** The project on screen. Clicking shows its folder, its description and its team. */
export function ProjectHeading({ project }: { project: Project }) {
  const teams = useTeams();
  const team = teams.data?.find(({ id }) => id === project.teamId);
  const git = useProjectGit(project.id);

  return (
    <>
      <button
        type="button"
        className="project-heading"
        popoverTarget={DETAILS_ID}
        title="Ver descrição, pasta e time"
      >
        <strong>{project.name}</strong>
        <span>{team ? `Time ${team.name}` : project.path}</span>
        {git.data && <span>{describeGit(git.data)}</span>}
        {project.permissions === "everything" && (
          <span className="trust-mark">Permite tudo sem perguntar</span>
        )}
      </button>
      <section
        id={DETAILS_ID}
        popover="auto"
        className="window popover project-details"
        aria-label="Projeto"
      >
        <h2 className="window-title">{project.name}</h2>
        <p className="path">{project.path}</p>
        {git.error && <Notice variant="error">{git.error.message}</Notice>}
        <ProjectBrief project={project} />
        <TrustToggle key={`trust-${project.id}`} project={project} />
        <CostCap
          key={`cap-${project.id}-${project.cycleCostCapMicros}`}
          project={project}
        />
        <ResumeAfterLimit key={`resume-${project.id}`} project={project} />
        <CeoUpdates key={`ceo-updates-${project.id}`} project={project} />
        <IdleRenewal key={`idle-renewal-${project.id}`} project={project} />
        <ProjectTeam key={project.id} project={project} />
      </section>
    </>
  );
}

function describeGit({ branch, changedFiles }: GitStatus): string {
  const changes =
    changedFiles === 1
      ? "1 arquivo alterado"
      : `${changedFiles} arquivos alterados`;
  return `${branch ?? "sem branch"} · ${changedFiles ? changes : "sem alterações"}`;
}
