import { type ReactNode, useState } from "react";
import {
  useDiscardProposal,
  useEditProposal,
  useHireTeam,
} from "../api/team-proposal";
import { type Agent, type AgentInput, PROVIDER_LABELS } from "../types/agent";
import type { Candidate, Proposal } from "../types/candidate";
import { AgentFields } from "./agent-fields";

interface TeamReviewProps {
  projectId: string;
  teamId: string;
  ceo: Agent;
  team: Agent[];
  proposal: Proposal;
  /** What the CEO understood of the project. */
  brief: ReactNode;
  /** The CEO is at work, so another proposal may be on its way. */
  isCeoWorking: boolean;
  onAskForChanges: (request: string) => void;
  /** The project may have a new team now. */
  onHired: () => void;
}

export function TeamReview({
  projectId,
  teamId,
  ceo,
  team: currentTeam,
  proposal,
  brief,
  isCeoWorking,
  onAskForChanges,
  onHired,
}: TeamReviewProps) {
  const { newTeam, candidates } = proposal;
  // People of a new team report only to each other or to the CEO.
  const team = newTeam === null ? currentTeam : [];
  const editProposal = useEditProposal(projectId);
  const discardProposal = useDiscardProposal(projectId);
  const hireTeam = useHireTeam(projectId, teamId);
  const [request, setRequest] = useState("");
  const everyone = [...team, ...candidates];
  const error = hireTeam.error ?? discardProposal.error;

  function change(id: string, values: Partial<AgentInput>) {
    hireTeam.reset();
    editProposal((current) =>
      current.map((candidate) =>
        candidate.id === id ? { ...candidate, ...values } : candidate,
      ),
    );
  }

  /** Whoever reported to the removed candidate now reports to that candidate's manager. */
  function remove({ id, reportsTo }: Candidate) {
    if (candidates.length === 1) {
      discardProposal.mutate();
      return;
    }
    hireTeam.reset();
    editProposal((current) =>
      current
        .filter((candidate) => candidate.id !== id)
        .map((candidate) =>
          candidate.reportsTo === id ? { ...candidate, reportsTo } : candidate,
        ),
    );
  }

  return (
    <section
      className="form onboarding review"
      aria-label="Proposta de contratação"
    >
      <h2>{ceo.name} quer contratar</h2>
      {brief}
      {newTeam !== null && (
        <p className="new-team">
          Para um time novo, <strong>{newTeam}</strong>, só deste projeto. Ao
          contratar, o time atual deixa esta sala e segue nos outros projetos.
        </p>
      )}
      <ul>
        {candidates.map((candidate) => {
          const manager =
            everyone.find(({ id }) => id === candidate.reportsTo) ?? ceo;
          return (
            <li
              key={candidate.id}
              className="candidate"
              data-provider={candidate.provider}
            >
              <header>
                <strong>{candidate.name}</strong>
                <span>{candidate.roleTitle}</span>
              </header>
              <p>{candidate.reason}</p>
              <small>
                {PROVIDER_LABELS[candidate.provider]}
                {candidate.model &&
                  `, ${candidate.model.id}${candidate.model.effort ? ` (${candidate.model.effort})` : ""}`}
                , responde a {manager.name}
              </small>
              <details>
                <summary>Ver e editar</summary>
                <div className="form">
                  <AgentFields
                    agentId={candidate.id}
                    value={candidate}
                    team={everyone}
                    onChange={(values) => change(candidate.id, values)}
                  />
                  <button
                    type="button"
                    className="button"
                    onClick={() => remove(candidate)}
                  >
                    Remover {candidate.name}
                  </button>
                </div>
              </details>
            </li>
          );
        })}
      </ul>
      {error && (
        <p className="error" role="alert">
          {error.message}
        </p>
      )}
      <div className="actions">
        <button
          type="button"
          className="button primary"
          disabled={hireTeam.isPending}
          onClick={() => hireTeam.mutate(proposal, { onSuccess: onHired })}
        >
          Contratar
        </button>
        <button
          type="button"
          className="button"
          disabled={discardProposal.isPending}
          onClick={() => discardProposal.mutate()}
        >
          Descartar
        </button>
      </div>
      {isCeoWorking ? (
        <p role="status">
          {ceo.name} está trabalhando e pode trocar esta proposta por outra.
        </p>
      ) : (
        <form
          className="form"
          onSubmit={(event) => {
            event.preventDefault();
            onAskForChanges(request.trim());
          }}
        >
          <label>
            O que mudar?
            <textarea
              rows={2}
              value={request}
              onChange={(event) => setRequest(event.target.value)}
              placeholder="Troque o QA por alguém de design."
            />
            <small>
              O novo pedido substitui esta proposta, com as suas edições.
            </small>
          </label>
          <button
            type="submit"
            className="button"
            disabled={request.trim() === ""}
          >
            Pedir mudanças a {ceo.name}
          </button>
        </form>
      )}
    </section>
  );
}
