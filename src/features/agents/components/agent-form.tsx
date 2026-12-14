import { useState } from "react";
import { useAnotherName, useSaveAgent, useSuggestedName } from "../api/agents";
import {
  type Agent,
  type AgentInput,
  OUTFIT_LABELS,
  type Outfit,
  PROVIDER_LABELS,
  type Provider,
} from "../types/agent";

interface AgentFormProps {
  teamId: string;
  team: Agent[];
  agent?: Agent;
  onSaved?: (agent: Agent) => void;
}

/** Without a name, the form shows the one the app suggested. */
type Draft = Omit<AgentInput, "name"> & { name?: string };

const EMPTY_AGENT: Draft = {
  roleTitle: "",
  instructions: "",
  outfit: "dev",
  provider: "claude",
  contextLimitTokens: 120_000,
  reportsTo: null,
};

function reportsToAgent(candidate: Agent, agentId: string, team: Agent[]): boolean {
  if (candidate.reportsTo === null) return false;
  if (candidate.reportsTo === agentId) return true;
  const manager = team.find((member) => member.id === candidate.reportsTo);
  return manager !== undefined && reportsToAgent(manager, agentId, team);
}

export function AgentForm({ teamId, team, agent, onSaved }: AgentFormProps) {
  const saveAgent = useSaveAgent(teamId, agent?.id);
  const suggestedName = useSuggestedName(teamId, !agent);
  const anotherName = useAnotherName(teamId);
  const [draft, setDraft] = useState<Draft>(agent ?? EMPTY_AGENT);
  const name = draft.name ?? suggestedName.data ?? "";
  const managers = agent
    ? team.filter((member) => member.id !== agent.id && !reportsToAgent(member, agent.id, team))
    : team;

  function change(values: Partial<Draft>) {
    saveAgent.reset();
    setDraft((current) => ({ ...current, ...values }));
  }

  return (
      <form
        className="form"
        onSubmit={(event) => {
          event.preventDefault();
          saveAgent.mutate({ ...draft, name }, { onSuccess: onSaved });
        }}
      >
        <label>
          Nome
          <span className="field-row">
            <input value={name} onChange={(event) => change({ name: event.target.value })} />
            <button
              type="button"
              className="button"
              disabled={anotherName.isPending}
              onClick={() =>
                anotherName.mutate(name, { onSuccess: (other) => change({ name: other }) })
              }
            >
              Outro nome
            </button>
          </span>
        </label>
        <label>
          Cargo
          <input
            value={draft.roleTitle}
            onChange={(event) => change({ roleTitle: event.target.value })}
            placeholder="Desenvolvedor backend"
          />
        </label>
        <label>
          Responde a
          <select
            value={draft.reportsTo ?? ""}
            onChange={(event) => change({ reportsTo: event.target.value || null })}
          >
            <option value="">Você</option>
            {managers.map((manager) => (
              <option key={manager.id} value={manager.id}>
                {manager.name} ({manager.roleTitle})
              </option>
            ))}
          </select>
        </label>
        <label>
          Executado por
          <select
            value={draft.provider}
            onChange={(event) => change({ provider: event.target.value as Provider })}
          >
            {Object.entries(PROVIDER_LABELS).map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label>
          Roupa
          <select
            value={draft.outfit}
            onChange={(event) => change({ outfit: event.target.value as Outfit })}
          >
            {Object.entries(OUTFIT_LABELS).map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label>
          Limite de contexto, em mil tokens
          <input
            type="number"
            step={10}
            value={draft.contextLimitTokens / 1000 || ""}
            onChange={(event) => {
              const thousands = Math.max(0, Number(event.target.value));
              change({ contextLimitTokens: Math.round(thousands * 1000) });
            }}
          />
          <small>Ao passar do limite, o guaxinim anota o que importa e começa um chat novo.</small>
        </label>
        <label>
          Instruções
          <textarea
            rows={6}
            value={draft.instructions}
            onChange={(event) => change({ instructions: event.target.value })}
            placeholder="O que este cargo faz, como trabalha e o que deve evitar."
          />
        </label>
        {saveAgent.error && (
          <p className="error" role="alert">
            {saveAgent.error.message}
          </p>
        )}
        <div className="actions">
          <button type="submit" className="button primary" disabled={saveAgent.isPending}>
            {agent ? "Salvar alterações" : "Adicionar à equipe"}
          </button>
          {saveAgent.isSuccess && <span role="status">Alterações salvas</span>}
        </div>
      </form>
  );
}
