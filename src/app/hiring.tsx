import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { useTeamProposal } from "../features/agents/api/team-proposal";
import { TeamReview } from "../features/agents/components/team-review";
import type { Agent } from "../features/agents/types/agent";
import {
  useAssignTask,
  useProjectFiles,
} from "../features/conversation/api/conversation";
import {
  type Project,
  projectsKey,
  teamsKey,
} from "../features/projects/api/projects";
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
export function Hiring({
  project,
  ceo,
  team,
  isCeoWorking,
  isOffered,
  onAsked,
}: HiringProps) {
  const queryClient = useQueryClient();
  const proposal = useTeamProposal(project.id);
  const assignTask = useAssignTask(project.id, ceo.id);
  const files = useProjectFiles(project.id, "");
  const [wish, setWish] = useState("");
  const error = proposal.error ?? assignTask.error ?? files.error;
  const ask = (request: string) =>
    assignTask.mutate(request, { onSuccess: onAsked });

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
            ask(
              `Mude a proposta de contratação em aberto, com a skill hiring: ${request}`,
            )
          }
          onHired={() => void refreshProjects()}
        />
        {assignTask.error && (
          <p className="error">{assignTask.error.message}</p>
        )}
      </>
    );
  }
  if (!isOffered || isCeoWorking) return null;
  const hasFiles = (files.data?.length ?? 0) > 0;
  const interview = () =>
    ask(
      "Quero montar o time deste projeto. Use a skill interview e me entreviste.",
    );
  return (
    <section className="form onboarding" aria-label="Montar o time">
      <p>
        {hasFiles
          ? `A pasta já tem arquivos. ${ceo.name} pode lê-los, descrever o projeto e propor um time.`
          : `A pasta está vazia. ${ceo.name} pode entrevistar você para entender o que construir.`}{" "}
        Ninguém é contratado sem a sua aprovação, e o trabalho de {ceo.name}{" "}
        gasta tokens do seu plano.
      </p>
      {error && (
        <p className="error" role="alert">
          {error.message}
        </p>
      )}
      <div className="actions">
        {hasFiles && (
          <button
            type="button"
            className="button primary"
            disabled={assignTask.isPending}
            onClick={() =>
              ask(
                "Conheça este projeto e proponha o time dele. Use a skill onboarding.",
              )
            }
          >
            Analisar o projeto
          </button>
        )}
        <button
          type="button"
          className={hasFiles ? "button" : "button primary"}
          disabled={assignTask.isPending || files.isPending}
          onClick={interview}
        >
          Conversar com {ceo.name}
        </button>
      </div>
      <form
        className="form"
        onSubmit={(event) => {
          event.preventDefault();
          ask(
            `Conheça este projeto e proponha o time dele. Use a skill onboarding. O que eu quero: ${wish.trim()}`,
          );
        }}
      >
        <label>
          Ou explique você mesmo
          <textarea
            rows={3}
            value={wish}
            onChange={(event) => setWish(event.target.value)}
            placeholder="Um jogo de plataforma em Godot, com fases curtas e pixel art."
          />
          <small>
            {ceo.name} usa o seu texto e confere a pasta antes de propor o time.
          </small>
        </label>
        <button
          type="submit"
          className="button"
          disabled={assignTask.isPending || wish.trim() === ""}
        >
          Enviar a {ceo.name}
        </button>
      </form>
    </section>
  );
}
