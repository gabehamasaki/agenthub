import { useQueries } from "@tanstack/react-query";
import { Button } from "hamasakis-ui/button";
import { CascadeSelect, type CascadeOption } from "hamasakis-ui/cascade-select";
import { Field } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { ProviderIcon } from "../../../components/provider-icon";
import { callCommand } from "../../../lib/tauri";
import { type Model, useModels } from "../api/models";
import { type AgentInput, PROVIDER_LABELS, type Provider } from "../types/agent";

export const EFFORT_LABELS: Record<string, string> = {
  low: "Baixo",
  medium: "Médio",
  high: "Alto",
  xhigh: "Muito alto",
  max: "Máximo",
};

const EFFORT_ORDER = Object.keys(EFFORT_LABELS);

/** Radix cannot hold an empty value, so "the CLI default" has its own. */
const DEFAULT = "default";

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

function modelOption(model: Model): CascadeOption {
  if (model.efforts.length === 0) return { value: model.id, label: model.name };
  return {
    value: model.id,
    label: model.name,
    children: [
      { value: DEFAULT, label: "Esforço padrão" },
      ...model.efforts.map(({ id, name }) => ({
        value: id,
        label: EFFORT_LABELS[id] ?? name,
        level: EFFORT_ORDER.indexOf(id) + 1 || undefined,
      })),
    ],
  };
}

function pathOf({ provider, model }: Runner, chosen: Model | undefined): string[] {
  if (!model) return [provider, DEFAULT];
  if (!chosen || chosen.efforts.length === 0) return [provider, model.id];
  return [provider, model.id, model.effort ?? DEFAULT];
}

function runnerOf(path: string[], models: Model[] | undefined): Runner {
  const [provider, modelId, effort] = path as [Provider, string, string | undefined];
  if (modelId === DEFAULT) return { provider, model: null };
  const chosen = models?.find(({ id }) => id === modelId);
  return { provider, model: { id: modelId, effort: effort && effort !== DEFAULT && chosen ? effort : null } };
}

/** The CLI, its model and the model's effort, each column opening beside the previous one. */
export function RunnerPicker({ value, providers, onChange }: RunnerPickerProps) {
  const { provider, model } = value;
  const offered = (Object.keys(PROVIDER_LABELS) as Provider[]).filter((id) => id === provider || providers.includes(id));
  const lists = useQueries({
    queries: offered.map((id) => ({
      queryKey: ["models", id],
      queryFn: () => callCommand<Model[]>("list_models", { provider: id }),
      staleTime: Infinity,
      gcTime: Infinity,
    })),
  });
  const modelsOf = (id: Provider) => lists[offered.indexOf(id)]?.data;
  const models = useModels(provider);
  const chosen = models.data?.find(({ id }) => id === model?.id);
  const hasEffort = !model?.effort || chosen?.efforts.some(({ id }) => id === model.effort);
  const isGone = models.data !== undefined && model !== null && (!chosen || !hasEffort);

  const options: CascadeOption[] = offered.map((id) => ({
    value: id,
    label: PROVIDER_LABELS[id],
    icon: <ProviderIcon provider={id} label={PROVIDER_LABELS[id]} />,
    children: [{ value: DEFAULT, label: "Padrão da CLI" }, ...(modelsOf(id) ?? []).map(modelOption)],
  }));

  return (
    <div className="flex flex-col gap-1.5">
      <Field label="Executado por">
        <CascadeSelect
          aria-label="Executado por"
          columns={[{ label: "CLI", iconOnly: true }, { label: "Modelo" }, { label: "Esforço" }]}
          options={options}
          value={pathOf(value, chosen)}
          formatValue={() => describe(value, chosen)}
          onValueChange={(path) => onChange(runnerOf(path, modelsOf(path[0] as Provider)))}
        />
      </Field>
      {models.isFetching && <small role="status" className="text-soft">Lendo os modelos da CLI…</small>}
      {models.error && !models.isFetching && (
        <Notice variant="error">
          <p>Não consegui ler os modelos. {models.error.message}</p>
          <Button type="button" size="sm" className="mt-2" onClick={() => void models.refetch()}>
            Tentar de novo
          </Button>
        </Notice>
      )}
      {isGone && (
        <Notice variant="error">
          A CLI não oferece mais essa combinação. Escolha outra para o guaxinim voltar a trabalhar.
        </Notice>
      )}
    </div>
  );
}
