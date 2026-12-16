import { useQueryClient } from "@tanstack/react-query";
import { Button } from "hamasakis-ui/button";
import { Field, Form, Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Window } from "hamasakis-ui/window";
import { useState } from "react";
import { useTeamProposal } from "../features/agents/api/team-proposal";
import { TeamReview } from "../features/agents/components/team-review";
import type { Agent } from "../features/agents/types/agent";
import { useAssignTask, useProjectFiles } from "../features/conversation/api/conversation";
import { useConnectedProviders } from "../features/plans/api/plans";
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
  const files = useProjectFiles(project.id, "");
  const providers = useConnectedProviders();
  const [wish, setWish] = useState("");
  const error = proposal.error ?? assignTask.error ?? files.error;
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
          providers={providers}
          brief={<ProjectBrief project={project} />}
          isCeoWorking={isCeoWorking}
          onAskForChanges={(request) =>
            ask(`Mude a proposta de contratação em aberto, com a skill hiring: ${request}`)
          }
          onHired={() => void refreshProjects()}
        />
        {assignTask.error && <Notice variant="error">{assignTask.error.message}</Notice>}
      </>
    );
  }
  if (!isOffered || isCeoWorking) return null;
  const hasFiles = (files.data?.length ?? 0) > 0;
  return (
    <Window className="onboarding" aria-label="Montar o time">
      <p>
        {hasFiles
          ? `A pasta já tem arquivos. ${ceo.name} pode lê-los, descrever o projeto e propor um time.`
          : `A pasta está vazia. ${ceo.name} pode entrevistar você para entender o que construir.`}{" "}
        Ninguém é contratado sem a sua aprovação, e o trabalho de {ceo.name} gasta tokens do seu
        plano.
      </p>
      {error && <Notice variant="error">{error.message}</Notice>}
      <div className="flex flex-wrap gap-2">
        {hasFiles && (
          <Button
            type="button"
            variant="primary"
            disabled={assignTask.isPending}
            onClick={() => ask("Conheça este projeto e proponha o time dele. Use a skill onboarding.")}
          >
            Analisar o projeto
          </Button>
        )}
        <Button
          type="button"
          variant={hasFiles ? "default" : "primary"}
          disabled={assignTask.isPending || files.isPending}
          onClick={() => ask("Quero montar o time deste projeto. Use a skill interview e me entreviste.")}
        >
          Conversar com {ceo.name}
        </Button>
      </div>
      <Form
        onSubmit={(event) => {
          event.preventDefault();
          ask(`Conheça este projeto e proponha o time dele. Use a skill onboarding. O que eu quero: ${wish.trim()}`);
        }}
      >
        <Field label="Ou explique você mesmo" hint={`${ceo.name} usa o seu texto e confere a pasta antes de propor o time.`}>
          <Textarea
            rows={3}
            value={wish}
            onChange={(event) => setWish(event.target.value)}
            placeholder="Um jogo de plataforma em Godot, com fases curtas e pixel art."
          />
        </Field>
        <Button type="submit" className="self-start" disabled={assignTask.isPending || wish.trim() === ""}>
          Enviar a {ceo.name}
        </Button>
      </Form>
    </Window>
  );
}
