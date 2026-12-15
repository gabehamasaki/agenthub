import type { ReactNode } from "react";
import { useCeo } from "../api/ceo";
import { type AgentInput, CAST, type Gender, GENDER_LABELS, type Provider, VOICE_LABELS, type Voice } from "../types/agent";
import { RunnerPicker } from "./runner-picker";

interface Member {
  id: string;
  name: string;
  roleTitle: string;
  area: string | null;
  reportsTo: string | null;
}

interface AgentFieldsProps {
  /** Absent for a new agent, who nobody reports to yet. */
  agentId?: string;
  value: AgentInput;
  team: Member[];
  providers: Provider[];
  /** Takes the place of the plain name field. */
  nameField?: ReactNode;
  /** The role and who the CEO reports to never change. */
  isCeo?: boolean;
  onChange: (values: Partial<AgentInput>) => void;
}

function reportsToAgent(candidate: Member, agentId: string, team: Member[]): boolean {
  if (candidate.reportsTo === null) return false;
  if (candidate.reportsTo === agentId) return true;
  const manager = team.find((member) => member.id === candidate.reportsTo);
  return manager !== undefined && reportsToAgent(manager, agentId, team);
}

export function AgentFields({ agentId, value, team, providers, nameField, isCeo, onChange }: AgentFieldsProps) {
  const ceo = useCeo();
  const areas = [...new Set(team.flatMap((member) => (member.area ? [member.area] : [])))];
  const managers = agentId
    ? team.filter((member) => member.id !== agentId && !reportsToAgent(member, agentId, team))
    : team;

  return (
    <>
      {nameField ?? (
        <label>
          Nome
          <input value={value.name} onChange={(event) => onChange({ name: event.target.value })} />
        </label>
      )}
      {!isCeo && (
        <>
          <label>
            Cargo
            <input
              value={value.roleTitle}
              onChange={(event) => onChange({ roleTitle: event.target.value })}
              placeholder="Desenvolvedor backend"
            />
          </label>
          <label>
            Área
            <input
              list="team-areas"
              value={value.area ?? ""}
              onChange={(event) => onChange({ area: event.target.value || null })}
              placeholder="Engenharia"
            />
            <datalist id="team-areas">
              {areas.map((area) => (
                <option key={area} value={area} />
              ))}
            </datalist>
          </label>
          <label>
            Responde a
            <select
              value={value.reportsTo ?? ""}
              onChange={(event) => onChange({ reportsTo: event.target.value || null })}
            >
              <option value="">{ceo.data ? `${ceo.data.name} (CEO)` : "CEO"}</option>
              {managers.map((manager) => (
                <option key={manager.id} value={manager.id}>
                  {manager.name} ({manager.roleTitle})
                </option>
              ))}
            </select>
          </label>
        </>
      )}
      <RunnerPicker value={value} providers={providers} onChange={onChange} />
      <label>
        Gênero
        <select
          value={value.gender ?? ""}
          onChange={(event) =>
            // The look and the voice follow the gender, so the ones picked for the old one go.
            onChange({ gender: (event.target.value || undefined) as Gender | undefined, outfit: undefined, voice: undefined })
          }
        >
          {!value.gender && <option value="">Pelo nome</option>}
          {Object.entries(GENDER_LABELS).map(([key, label]) => (
            <option key={key} value={key}>
              {label}
            </option>
          ))}
        </select>
        <small>Define o visual do guaxinim e a voz que lê as respostas.</small>
      </label>
      <label>
        Roupa
        <select
          value={value.outfit ?? ""}
          onChange={(event) => onChange({ outfit: event.target.value || undefined })}
        >
          {!value.outfit && <option value="">Escolhida pelo app</option>}
          {Object.entries(CAST).map(([series, characters]) => (
            <optgroup key={series} label={series}>
              {characters.map((character) => (
                <option key={character} value={character.toLowerCase()}>
                  {character}
                </option>
              ))}
            </optgroup>
          ))}
        </select>
      </label>
      <label>
        Voz
        <select
          value={value.voice ?? ""}
          onChange={(event) => onChange({ voice: (event.target.value || undefined) as Voice | undefined })}
        >
          {!value.voice && <option value="">Escolhida pelo app</option>}
          {Object.entries(VOICE_LABELS).map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
        <small>Usada para ler as respostas em voz alta.</small>
      </label>
      <label>
        Instruções
        <textarea
          rows={6}
          value={value.instructions}
          onChange={(event) => onChange({ instructions: event.target.value })}
          placeholder={
            isCeo
              ? "O CEO já segue o prompt padrão, que você edita em Prompts. Escreva aqui só o que quiser somar."
              : "O que este cargo faz, como trabalha e o que deve evitar."
          }
        />
      </label>
    </>
  );
}
