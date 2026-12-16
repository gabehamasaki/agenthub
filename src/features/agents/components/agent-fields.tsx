import { Field, Input, Textarea } from "hamasakis-ui/form";
import { Select } from "hamasakis-ui/select";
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

/** Radix Select cannot hold an empty value, so "unset" has its own. */
const UNSET = "unset";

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

  const orUnset = (id: string) => (id === UNSET ? undefined : id);

  return (
    <>
      {nameField ?? (
        <Field label="Nome">
          <Input value={value.name} onChange={(event) => onChange({ name: event.target.value })} />
        </Field>
      )}
      {!isCeo && (
        <>
          <Field label="Cargo">
            <Input
              value={value.roleTitle}
              onChange={(event) => onChange({ roleTitle: event.target.value })}
              placeholder="Desenvolvedor backend"
            />
          </Field>
          <Field label="Área">
            <Input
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
          </Field>
          <Field label="Responde a">
            <Select
              value={value.reportsTo ?? UNSET}
              onValueChange={(id) => onChange({ reportsTo: orUnset(id) ?? null })}
              options={[
                { value: UNSET, label: ceo.data ? `${ceo.data.name} (CEO)` : "CEO" },
                ...managers.map((manager) => ({
                  value: manager.id,
                  label: `${manager.name} (${manager.roleTitle})`,
                })),
              ]}
            />
          </Field>
        </>
      )}
      <RunnerPicker value={value} providers={providers} onChange={onChange} />
      <Field label="Gênero" hint="Define o visual do guaxinim e a voz que lê as respostas.">
        <Select
          value={value.gender ?? UNSET}
          // The look and the voice follow the gender, so the ones picked for the old one go.
          onValueChange={(key) => onChange({ gender: orUnset(key) as Gender | undefined, outfit: undefined, voice: undefined })}
          options={[
            ...(value.gender ? [] : [{ value: UNSET, label: "Pelo nome" }]),
            ...Object.entries(GENDER_LABELS).map(([key, label]) => ({ value: key, label })),
          ]}
        />
      </Field>
      <Field label="Roupa">
        <Select
          value={value.outfit ?? UNSET}
          onValueChange={(outfit) => onChange({ outfit: orUnset(outfit) })}
          options={[
            ...(value.outfit ? [] : [{ value: UNSET, label: "Escolhida pelo app" }]),
            ...Object.entries(CAST).flatMap(([series, characters]) =>
              characters.map((character) => ({
                value: character.toLowerCase(),
                label: `${character} · ${series}`,
              })),
            ),
          ]}
        />
      </Field>
      <Field label="Voz" hint="Usada para ler as respostas em voz alta.">
        <Select
          value={value.voice ?? UNSET}
          onValueChange={(voice) => onChange({ voice: orUnset(voice) as Voice | undefined })}
          options={[
            ...(value.voice ? [] : [{ value: UNSET, label: "Escolhida pelo app" }]),
            ...Object.entries(VOICE_LABELS).map(([key, label]) => ({ value: key, label })),
          ]}
        />
      </Field>
      <Field label="Instruções">
        <Textarea
          rows={6}
          value={value.instructions}
          onChange={(event) => onChange({ instructions: event.target.value })}
          placeholder={
            isCeo
              ? "O CEO já segue o prompt padrão, que você edita em Prompts. Escreva aqui só o que quiser somar."
              : "O que este cargo faz, como trabalha e o que deve evitar."
          }
        />
      </Field>
    </>
  );
}
