import { useState } from "react";
import { useAnotherName, useSaveAgent, useSuggestedName } from "../api/agents";
import type { Agent, AgentInput } from "../types/agent";
import { AgentFields } from "./agent-fields";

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
  model: null,
  contextLimitTokens: 120_000,
  reportsTo: null,
};

export function AgentForm({ teamId, team, agent, onSaved }: AgentFormProps) {
  const saveAgent = useSaveAgent(teamId, agent?.id);
  const suggestedName = useSuggestedName(teamId, !agent);
  const anotherName = useAnotherName(teamId);
  const [draft, setDraft] = useState<Draft>(agent ?? EMPTY_AGENT);
  const name = draft.name ?? suggestedName.data ?? "";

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
        <AgentFields
          agentId={agent?.id}
          value={{ ...draft, name }}
          team={team}
          onChange={change}
          nameAction={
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
          }
        />
        {saveAgent.error && (
          <p className="error" role="alert">
            {saveAgent.error.message}
          </p>
        )}
        <div className="actions">
          <button type="submit" className="button primary" disabled={saveAgent.isPending}>
            {agent ? "Salvar alterações" : "Contratar"}
          </button>
          {saveAgent.isSuccess && <span role="status">Alterações salvas</span>}
        </div>
      </form>
  );
}
