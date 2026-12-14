import { useCeo } from "../api/ceo";
import { useEditProposal, useHireTeam } from "../api/team-proposal";
import { type AgentInput, PROVIDER_LABELS } from "../types/agent";
import type { Candidate } from "../types/candidate";
import { AgentFields } from "./agent-fields";

interface TeamReviewProps {
  projectId: string;
  teamId: string;
  candidates: Candidate[];
}

export function TeamReview({ projectId, teamId, candidates }: TeamReviewProps) {
  const ceo = useCeo();
  const proposal = useEditProposal(projectId);
  const hireTeam = useHireTeam(projectId, teamId);

  function change(id: string, values: Partial<AgentInput>) {
    hireTeam.reset();
    proposal.edit((current) =>
      current.map((candidate) => (candidate.id === id ? { ...candidate, ...values } : candidate)),
    );
  }

  /** Whoever reported to the removed candidate now reports to that candidate's manager. */
  function remove({ id, reportsTo }: Candidate) {
    hireTeam.reset();
    proposal.edit((current) =>
      current
        .filter((candidate) => candidate.id !== id)
        .map((candidate) => (candidate.reportsTo === id ? { ...candidate, reportsTo } : candidate)),
    );
  }

  return (
    <form
      className="form onboarding review"
      onSubmit={(event) => {
        event.preventDefault();
        hireTeam.mutate(candidates);
      }}
    >
      <h2>Time proposto</h2>
      {candidates.length === 0 && <p>Você removeu todos. Descarte a proposta para recomeçar.</p>}
      <ul>
        {candidates.map((candidate) => {
          const manager = candidates.find(({ id }) => id === candidate.reportsTo);
          return (
            <li key={candidate.id} className="candidate" data-provider={candidate.provider}>
              <header>
                <strong>{candidate.name}</strong>
                <span>{candidate.roleTitle}</span>
              </header>
              <p>{candidate.reason}</p>
              <small>
                {PROVIDER_LABELS[candidate.provider]}, responde a {manager?.name ?? ceo.data?.name ?? "CEO"}
              </small>
              <details>
                <summary>Ver e editar</summary>
                <div className="form">
                  <AgentFields
                    agentId={candidate.id}
                    value={candidate}
                    team={candidates}
                    onChange={(values) => change(candidate.id, values)}
                  />
                  <button type="button" className="button" onClick={() => remove(candidate)}>
                    Remover {candidate.name}
                  </button>
                </div>
              </details>
            </li>
          );
        })}
      </ul>
      {hireTeam.error && (
        <p className="error" role="alert">
          {hireTeam.error.message}
        </p>
      )}
      <div className="actions">
        <button
          type="submit"
          className="button primary"
          disabled={candidates.length === 0 || hireTeam.isPending}
        >
          Criar time
        </button>
        <button type="button" className="button" onClick={() => void proposal.discard()}>
          Descartar proposta
        </button>
      </div>
    </form>
  );
}
