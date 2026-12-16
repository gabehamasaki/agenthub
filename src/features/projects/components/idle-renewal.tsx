import { Button } from "hamasakis-ui/button";
import { Field } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Select } from "hamasakis-ui/select";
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
    <div className="flex flex-col gap-3">
      <Field
        label="Renovar o contexto de quem está ocioso"
        hint="Sem tarefa, fila, reunião ou aprovação pendente, o agente com mais desse tanto do contexto cheio deixa uma nota e o próximo chat começa leve."
      >
        <Select
          value={String(project.idleRenewalPercent)}
          disabled={setPercent.isPending}
          onValueChange={(value) => setPercent.mutate(Number(value))}
          options={CHOICES.map(({ percent, label }) => ({ value: String(percent), label }))}
        />
      </Field>
      <Button type="button" className="self-start" disabled={renew.isPending} onClick={() => renew.mutate()}>
        {renew.isPending ? "Renovando…" : "Renovar agora os ociosos"}
      </Button>
      {renew.data !== undefined && (
        <p role="status">
          {renew.data === 0 ? "Ninguém precisou renovar." : `${renew.data} agente(s) renovado(s).`}
        </p>
      )}
      {(setPercent.error || renew.error) && (
        <Notice variant="error">{(setPercent.error ?? renew.error)?.message}</Notice>
      )}
    </div>
  );
}
