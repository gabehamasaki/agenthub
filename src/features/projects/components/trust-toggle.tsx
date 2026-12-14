import { type Project, useAllowEverything } from "../api/projects";

/** Lets the agents of the project work without asking for permission. */
export function TrustToggle({ project }: { project: Project }) {
  const allowEverything = useAllowEverything(project.id);

  return (
    <div className="form trust">
      <label>
        <input
          type="checkbox"
          checked={project.allowsEverything}
          disabled={allowEverything.isPending}
          onChange={(event) => allowEverything.mutate(event.target.checked)}
        />
        Permitir tudo neste projeto
      </label>
      <small>
        Os guaxinins rodam comandos e mudam ou apagam arquivos sem perguntar a você, até você desligar.
      </small>
      {allowEverything.error && (
        <p className="error" role="alert">
          {allowEverything.error.message}
        </p>
      )}
    </div>
  );
}
