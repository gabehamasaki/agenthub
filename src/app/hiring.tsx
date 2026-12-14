import { useQueryClient } from "@tanstack/react-query";
import { useTeamProposal } from "../features/agents/api/team-proposal";
import { TeamReview } from "../features/agents/components/team-review";
import type { Agent } from "../features/agents/types/agent";
import { useAssignTask } from "../features/conversation/api/conversation";
import { type Project, projectsKey, teamsKey } from "../features/projects/api/projects";
import { ProjectBrief } from "../features/projects/components/project-brief";

interface HiringProps {
  project: Project;
  ceo: Agent;
  team: Agent[];
  isCeoWorking: boolean;
  /** An open proposal is always shown. */
  isOffered: boolean;
  /** The CEO got a request. */
  onAsked: () => void;
}

/** Where the user asks the CEO for a team and reviews who the CEO wants to hire. */
export function Hiring({ project, ceo, team, isCeoWorking, isOffered, onAsked }: HiringProps) {
  const queryClient = useQueryClient();
  const proposal = useTeamProposal(project.id);
  const assignTask = useAssignTask(project.id, ceo.id);
  const error = proposal.error ?? assignTask.error;
  const ask = (request: string) => assignTask.mutate(request, { onSuccess: onAsked });

  const refreshProjects = () =>
    Promise.all([
      queryClient.invalidateQueries({ queryKey: projectsKey }),
      queryClient.invalidateQueries({ queryKey: teamsKey }),
    ]);

  if (proposal.data && proposal.data.candidates.length > 0) {
    return (
      <>
        <TeamReview
          projectId={project.id}
          teamId={project.teamId}
          ceo={ceo}
          team={team}
          proposal={proposal.data}
          brief={<ProjectBrief project={project} />}
          isCeoWorking={isCeoWorking}
          onAskForChanges={(request) =>
            ask(`Mude a proposta de contratação em aberto, com a skill hiring: ${request}`)
          }
          onHired={() => void refreshProjects()}
        />
        {assignTask.error && <p className="error">{assignTask.error.message}</p>}
      </>
    );
  }
  if (!isOffered || isCeoWorking) return null;
  return (
    <section className="form onboarding">
      <p>
        {ceo.name} lê a pasta, descreve o projeto e propõe um time. Ninguém é contratado sem a sua
        aprovação. A leitura gasta tokens do seu plano.
      </p>
      {error && (
        <p className="error" role="alert">
          {error.message}
        </p>
      )}
      <button
        type="button"
        className="button primary"
        disabled={assignTask.isPending}
        onClick={() => ask("Conheça este projeto e proponha o time dele. Use a skill onboarding.")}
      >
        Pedir um time a {ceo.name}
      </button>
    </section>
  );
}
