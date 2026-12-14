import { useModels } from "../api/models";
import type { ModelChoice, Provider } from "../types/agent";

const EFFORT_LABELS: Record<string, string> = {
  low: "Baixo",
  medium: "Médio",
  high: "Alto",
  xhigh: "Muito alto",
  max: "Máximo",
};

interface ModelFieldsProps {
  provider: Provider;
  value: ModelChoice | null;
  onChange: (value: ModelChoice | null) => void;
}

export function ModelFields({ provider, value, onChange }: ModelFieldsProps) {
  const models = useModels(provider);
  const chosen = models.data?.find(({ id }) => id === value?.id);
  const efforts = chosen?.efforts ?? [];
  const hasEffort = value?.effort == null || efforts.some(({ id }) => id === value.effort);
  const isGone = models.data !== undefined && value !== null && (!chosen || !hasEffort);

  function chooseModel(id: string) {
    const next = models.data?.find((model) => model.id === id);
    if (!next) return onChange(null);
    const keepsEffort = next.efforts.some((effort) => effort.id === value?.effort);
    onChange({ id, effort: keepsEffort ? (value?.effort ?? null) : null });
  }

  return (
    <>
      <label>
        Modelo
        <select
          value={value?.id ?? ""}
          disabled={!models.data}
          onChange={(event) => chooseModel(event.target.value)}
        >
          <option value="">Padrão da CLI</option>
          {value && !chosen && <option value={value.id}>{value.id}</option>}
          {models.data?.map((model) => (
            <option key={model.id} value={model.id}>
              {model.name}
            </option>
          ))}
        </select>
        {models.isFetching && <small role="status">Lendo os modelos da CLI…</small>}
      </label>
      {models.error && !models.isFetching && (
        <div className="error" role="alert">
          <p>Não consegui ler os modelos. {models.error.message}</p>
          <button type="button" className="button" onClick={() => void models.refetch()}>
            Tentar de novo
          </button>
        </div>
      )}
      {value && (efforts.length > 0 || value.effort) && (
        <label>
          Esforço
          <select
            value={value.effort ?? ""}
            disabled={!models.data}
            onChange={(event) => onChange({ ...value, effort: event.target.value || null })}
          >
            <option value="">Padrão do modelo</option>
            {value.effort && !efforts.some(({ id }) => id === value.effort) && (
              <option value={value.effort}>{EFFORT_LABELS[value.effort] ?? value.effort}</option>
            )}
            {efforts.map(({ id, name }) => (
              <option key={id} value={id}>
                {EFFORT_LABELS[id] ?? name}
              </option>
            ))}
          </select>
          <small>Mais esforço pensa melhor, demora mais e gasta mais do plano.</small>
        </label>
      )}
      {isGone && (
        <p className="error" role="alert">
          A CLI não oferece mais essa combinação. Escolha outra para o guaxinim voltar a trabalhar.
        </p>
      )}
    </>
  );
}
