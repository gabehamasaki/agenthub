import { Button } from "hamasakis-ui/button";
import { Form } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { useState } from "react";
import { useSaveAgent, useSuggestedName } from "../api/agents";
import type { Agent, AgentInput, Provider } from "../types/agent";
import { AgentFields } from "./agent-fields";
import { NameField } from "./name-field";

interface AgentFormProps {
  /** `null` for the CEO. */
  teamId: string | null;
  team: Agent[];
  agent?: Agent;
  /** The CLIs the user is logged in to; a new agent starts with the first. */
  providers: Provider[];
  onSaved?: (agent: Agent) => void;
}

/** Without a name, the form shows the one the app suggested. */
type Draft = Omit<AgentInput, "name"> & { name?: string };

const EMPTY_AGENT: Omit<Draft, "provider"> = {
  roleTitle: "",
  area: null,
  instructions: "",
  model: null,
  reportsTo: null,
};

export function AgentForm({ teamId, team, agent, providers, onSaved }: AgentFormProps) {
  const saveAgent = useSaveAgent(teamId, agent?.id);
  const suggestedName = useSuggestedName(teamId, !agent);
  const [draft, setDraft] = useState<Draft>(agent ?? { ...EMPTY_AGENT, provider: providers[0] });
  const name = draft.name ?? suggestedName.data ?? "";

  function change(values: Partial<Draft>) {
    saveAgent.reset();
    setDraft((current) => ({ ...current, ...values }));
  }

  return (
      <Form
        onSubmit={(event) => {
          event.preventDefault();
          saveAgent.mutate({ ...draft, name }, { onSuccess: onSaved });
        }}
      >
        <AgentFields
          agentId={agent?.id}
          value={{ ...draft, name }}
          team={team}
          providers={providers}
          onChange={change}
          isCeo={teamId === null}
          nameField={
            <NameField teamId={teamId} value={name} onChange={(other) => change({ name: other })} />
          }
        />
        {saveAgent.error && <Notice variant="error">{saveAgent.error.message}</Notice>}
        <div className="flex items-center gap-3">
          <Button type="submit" variant="primary" disabled={saveAgent.isPending}>
            {agent ? "Salvar alterações" : "Contratar"}
          </Button>
          {saveAgent.isSuccess && <span role="status">Alterações salvas</span>}
        </div>
      </Form>
  );
}
