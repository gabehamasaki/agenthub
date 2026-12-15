import { type Project, useSetCeoUpdates } from "../api/projects";

/** Whether the CEO reports on the board to the user, without anyone having to ask. */
export function CeoUpdates({ project }: { project: Project }) {
  const setUpdates = useSetCeoUpdates(project.id);

  return (
    <div className="form trust">
      <label>
        <input
          type="checkbox"
          checked={project.ceoUpdates}
          disabled={setUpdates.isPending}
          onChange={(event) => setUpdates.mutate(event.target.checked)}
        />
        <span>
          Repasse do CEO sobre o andamento
          <small>
            A cada 30 minutos, se algum card andou, você recebe um aviso com o que mudou. Não gasta tokens.
          </small>
        </span>
      </label>
      {setUpdates.error && (
        <p className="error" role="alert">
          {setUpdates.error.message}
        </p>
      )}
    </div>
  );
}
