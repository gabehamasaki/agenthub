import { useState } from "react";
import { useSaveAgent, useSuggestedName } from "../api/agents";
import type { Agent, AgentInput } from "../types/agent";
import { AgentFields } from "./agent-fields";
import { NameField } from "./name-field";

interface AgentFormProps {
  /** `null` for the CEO. */
  teamId: string | null;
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
  reportsTo: null,
};

export function AgentForm({ teamId, team, agent, onSaved }: AgentFormProps) {
  const saveAgent = useSaveAgent(teamId, agent?.id);
  const suggestedName = useSuggestedName(teamId, !agent);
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
          isCeo={teamId === null}
          nameField={
            <NameField teamId={teamId} value={name} onChange={(other) => change({ name: other })} />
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
