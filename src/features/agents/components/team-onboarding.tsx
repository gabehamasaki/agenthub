import { useState } from "react";
import { hasErrorCode } from "../../../lib/tauri";
import { useCancelProposal, useTeamProposal } from "../api/team-proposal";
import { PROVIDER_LABELS, type Provider } from "../types/agent";
import { TeamReview } from "./team-review";

interface TeamOnboardingProps {
  projectId: string;
  teamId: string;
  /** A reading or a proposal already under way is always shown. */
  isOffered: boolean;
}

/** An agent reads the project and suggests a team, which the user reviews before hiring. */
export function TeamOnboarding({ projectId, teamId, isOffered }: TeamOnboardingProps) {
  const [provider, setProvider] = useState<Provider>("claude");
  const proposal = useTeamProposal(projectId, provider);
  const cancelProposal = useCancelProposal(projectId);
  const error = hasErrorCode(proposal.error, "scanCancelled") ? null : proposal.error;

  if (proposal.data) {
    return <TeamReview projectId={projectId} teamId={teamId} candidates={proposal.data} />;
  }
  if (proposal.isFetching) {
    return (
      <section className="onboarding" aria-busy="true">
        <p role="status">
          <strong>Lendo o projeto…</strong> Costuma levar cerca de um minuto, ou mais em projetos
          grandes. Você pode usar outras salas enquanto isso.
        </p>
        <button
          type="button"
          className="button"
          disabled={cancelProposal.isPending}
          onClick={() => cancelProposal.mutate()}
        >
          Cancelar
        </button>
      </section>
    );
  }
  if (!isOffered) return null;
  return (
    <form
      className="form onboarding"
      onSubmit={(event) => {
        event.preventDefault();
        void proposal.refetch();
      }}
    >
      <p>
        Um agente lê a pasta do projeto e propõe de 2 a 5 guaxinins. Nada é criado antes da sua
        revisão. A leitura gasta tokens do seu plano.
      </p>
      <label>
        Quem lê o projeto
        <select
          value={provider}
          onChange={(event) => setProvider(event.target.value as Provider)}
        >
          {Object.entries(PROVIDER_LABELS).map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
      </label>
      {error && (
        <p className="error" role="alert">
          {error.message}
        </p>
      )}
      <button type="submit" className="button primary">
        Montar o time para mim
      </button>
    </form>
  );
}
