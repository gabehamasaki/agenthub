import { type Project, useRenewIdleChats, useSetIdleRenewalPercent } from "../api/projects";

const CHOICES = [
  { percent: 0, label: "Desligado" },
  { percent: 10, label: "10%" },
  { percent: 25, label: "25%" },
  { percent: 50, label: "50%" },
];

/** When idle agents swap a heavy chat for a note, and a way to do it right now. */
export function IdleRenewal({ project }: { project: Project }) {
  const setPercent = useSetIdleRenewalPercent(project.id);
  const renew = useRenewIdleChats(project.id);

  return (
    <div className="form trust">
      <label>
        <span>
          Renovar o contexto de quem está ocioso
          <small>
            Sem tarefa, fila, reunião ou aprovação pendente, o agente com mais desse tanto do contexto cheio deixa uma nota e o próximo chat começa leve.
          </small>
        </span>
        <select
          value={project.idleRenewalPercent}
          disabled={setPercent.isPending}
          onChange={(event) => setPercent.mutate(Number(event.target.value))}
        >
          {CHOICES.map(({ percent, label }) => (
            <option key={percent} value={percent}>
              {label}
            </option>
          ))}
        </select>
      </label>
      <button type="button" className="button" disabled={renew.isPending} onClick={() => renew.mutate()}>
        {renew.isPending ? "Renovando…" : "Renovar agora os ociosos"}
      </button>
      {renew.data !== undefined && (
        <p role="status">
          {renew.data === 0 ? "Ninguém precisou renovar." : `${renew.data} agente(s) renovado(s).`}
        </p>
      )}
      {(setPercent.error || renew.error) && (
        <p className="error" role="alert">
          {(setPercent.error ?? renew.error)?.message}
        </p>
      )}
    </div>
  );
}
