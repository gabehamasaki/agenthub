import type { ReactNode } from "react";
import {
  type AgentInput,
  OUTFIT_LABELS,
  type Outfit,
  PROVIDER_LABELS,
  type Provider,
} from "../types/agent";
import { ModelFields } from "./model-fields";

interface Member {
  id: string;
  name: string;
  roleTitle: string;
  reportsTo: string | null;
}

interface AgentFieldsProps {
  /** Absent for a new agent, who nobody reports to yet. */
  agentId?: string;
  value: AgentInput;
  team: Member[];
  /** Shown next to the name. */
  nameAction?: ReactNode;
  onChange: (values: Partial<AgentInput>) => void;
}

function reportsToAgent(candidate: Member, agentId: string, team: Member[]): boolean {
  if (candidate.reportsTo === null) return false;
  if (candidate.reportsTo === agentId) return true;
  const manager = team.find((member) => member.id === candidate.reportsTo);
  return manager !== undefined && reportsToAgent(manager, agentId, team);
}

export function AgentFields({ agentId, value, team, nameAction, onChange }: AgentFieldsProps) {
  const managers = agentId
    ? team.filter((member) => member.id !== agentId && !reportsToAgent(member, agentId, team))
    : team;

  return (
    <>
      <label>
        Nome
        <span className="field-row">
          <input value={value.name} onChange={(event) => onChange({ name: event.target.value })} />
          {nameAction}
        </span>
      </label>
      <label>
        Cargo
        <input
          value={value.roleTitle}
          onChange={(event) => onChange({ roleTitle: event.target.value })}
          placeholder="Desenvolvedor backend"
        />
      </label>
      <label>
        Responde a
        <select
          value={value.reportsTo ?? ""}
          onChange={(event) => onChange({ reportsTo: event.target.value || null })}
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
          value={value.provider}
          onChange={(event) => onChange({ provider: event.target.value as Provider, model: null })}
        >
          {Object.entries(PROVIDER_LABELS).map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
      </label>
      <ModelFields
        provider={value.provider}
        value={value.model}
        onChange={(model) => onChange({ model })}
      />
      <label>
        Roupa
        <select
          value={value.outfit}
          onChange={(event) => onChange({ outfit: event.target.value as Outfit })}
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
          value={value.contextLimitTokens / 1000 || ""}
          onChange={(event) => {
            const thousands = Math.max(0, Number(event.target.value));
            onChange({ contextLimitTokens: Math.round(thousands * 1000) });
          }}
        />
        <small>Ao passar do limite, o guaxinim anota o que importa e começa um chat novo.</small>
      </label>
      <label>
        Instruções
        <textarea
          rows={6}
          value={value.instructions}
          onChange={(event) => onChange({ instructions: event.target.value })}
          placeholder="O que este cargo faz, como trabalha e o que deve evitar."
        />
      </label>
    </>
  );
}
