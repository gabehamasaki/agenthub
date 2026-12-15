import { type ReactNode, useId, useRef, useState } from "react";
import { type Model, useModels } from "../api/models";
import { ProviderIcon } from "../../../components/provider-icon";
import { type AgentInput, PROVIDER_LABELS, type Provider } from "../types/agent";

export const EFFORT_LABELS: Record<string, string> = {
  low: "Baixo",
  medium: "Médio",
  high: "Alto",
  xhigh: "Muito alto",
  max: "Máximo",
};

type Runner = Pick<AgentInput, "provider" | "model">;

interface RunnerPickerProps {
  value: Runner;
  /** The CLIs the user is logged in to. The chosen one is always offered. */
  providers: Provider[];
  onChange: (value: Runner) => void;
}

function describe({ model }: Runner, chosen: Model | undefined): string {
  if (!model) return "modelo padrão";
  const name = chosen?.name ?? model.id;
  if (!model.effort) return name;
  return `${name}, esforço ${(EFFORT_LABELS[model.effort] ?? model.effort).toLowerCase()}`;
}

/** The CLI, its model and the model's effort, each column opening beside the previous one. */
export function RunnerPicker({ value, providers, onChange }: RunnerPickerProps) {
  const { provider, model } = value;
  const labelId = useId();
  const toggle = useRef<HTMLButtonElement>(null);
  const [isOpen, setIsOpen] = useState(false);
  const models = useModels(provider);
  const chosen = models.data?.find(({ id }) => id === model?.id);
  const efforts = chosen?.efforts ?? [];
  const hasEffort = !model?.effort || efforts.some(({ id }) => id === model.effort);
  const isGone = models.data !== undefined && model !== null && (!chosen || !hasEffort);

  function close() {
    setIsOpen(false);
    toggle.current?.focus();
  }

  function chooseModel(next: Model) {
    const keepsEffort = next.efforts.some(({ id }) => id === model?.effort);
    onChange({ provider, model: { id: next.id, effort: keepsEffort ? (model?.effort ?? null) : null } });
  }

  function chooseEffort(effort: string | null) {
    if (chosen) onChange({ provider, model: { id: chosen.id, effort } });
    close();
  }

  return (
    <div
      className="field"
      role="group"
      aria-labelledby={labelId}
      onKeyDown={(event) => {
        if (event.key === "Escape" && isOpen) close();
      }}
    >
      <span id={labelId}>Executado por</span>
      <button
        ref={toggle}
        type="button"
        className="runner-toggle"
        aria-expanded={isOpen}
        aria-label={`${PROVIDER_LABELS[provider]}, ${describe(value, chosen)}`}
        onClick={() => setIsOpen(!isOpen)}
      >
        <ProviderIcon provider={provider} label={PROVIDER_LABELS[provider]} />
        {describe(value, chosen)}
      </button>
      {isOpen && (
        <div className="runner-columns">
          <div role="group" aria-label="CLI">
            {(Object.keys(PROVIDER_LABELS) as Provider[])
              .filter((id) => id === provider || providers.includes(id))
              .map((id) => (
              <Option
                key={id}
                label={<ProviderIcon provider={id} label={PROVIDER_LABELS[id]} />}
                title={PROVIDER_LABELS[id]}
                isChosen={id === provider}
                onChoose={() => id !== provider && onChange({ provider: id, model: null })}
              />
            ))}
          </div>
          <div role="group" aria-label="Modelo">
            <Option
              label="Padrão da CLI"
              isChosen={model === null}
              onChoose={() => onChange({ provider, model: null })}
            />
            {models.data?.map((option) => (
              <Option
                key={option.id}
                label={option.name}
                isChosen={option.id === model?.id}
                onChoose={() => chooseModel(option)}
              />
            ))}
            {models.isFetching && <small role="status">Lendo os modelos da CLI…</small>}
          </div>
          {efforts.length > 0 && (
            <div role="group" aria-label="Esforço">
              <Option
                label="Esforço padrão"
                isChosen={!model?.effort}
                onChoose={() => chooseEffort(null)}
              />
              {efforts.map(({ id, name }) => (
                <Option
                  key={id}
                  label={EFFORT_LABELS[id] ?? name}
                  isChosen={id === model?.effort}
                  onChoose={() => chooseEffort(id)}
                />
              ))}
            </div>
          )}
        </div>
      )}
      {isOpen && efforts.length > 0 && (
        <small>Mais esforço pensa melhor, demora mais e gasta mais do plano.</small>
      )}
      {models.error && !models.isFetching && (
        <div className="error" role="alert">
          <p>Não consegui ler os modelos. {models.error.message}</p>
          <button type="button" className="button" onClick={() => void models.refetch()}>
            Tentar de novo
          </button>
        </div>
      )}
      {isGone && (
        <p className="error" role="alert">
          A CLI não oferece mais essa combinação. Escolha outra para o guaxinim voltar a trabalhar.
        </p>
      )}
    </div>
  );
}

interface OptionProps {
  label: ReactNode;
  title?: string;
  isChosen: boolean;
  onChoose: () => void;
}

function Option({ label, title, isChosen, onChoose }: OptionProps) {
  return (
    <button type="button" title={title} aria-pressed={isChosen} onClick={onChoose}>
      {label}
    </button>
  );
}
