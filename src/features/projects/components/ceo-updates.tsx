import { Checkbox } from "hamasakis-ui/checkbox";
import { Notice } from "hamasakis-ui/notice";
import { type Project, useSetCeoUpdates } from "../api/projects";

/** Whether the CEO reports on the board to the user, without anyone having to ask. */
export function CeoUpdates({ project }: { project: Project }) {
  const setUpdates = useSetCeoUpdates(project.id);

  return (
    <div className="flex flex-col gap-3">
      <label className="flex cursor-pointer items-start gap-2.5">
        <Checkbox
          checked={project.ceoUpdates}
          disabled={setUpdates.isPending}
          onCheckedChange={(checked) => setUpdates.mutate(checked === true)}
        />
        <span className="flex flex-col">
          Repasse do CEO sobre o andamento
          <small className="text-soft">
            A cada 30 minutos, se algum card andou, você recebe um aviso com o que mudou. Não gasta tokens.
          </small>
        </span>
      </label>
      {setUpdates.error && <Notice variant="error">{setUpdates.error.message}</Notice>}
    </div>
  );
}
