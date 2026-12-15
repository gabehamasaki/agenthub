import { type Permissions, type Project, useSetPermissions } from "../api/projects";

const CHOICES: { value: Permissions; label: string; help: string }[] = [
  {
    value: "ask",
    label: "Perguntar sempre",
    help: "Cada comando e cada mudança em arquivo espera a sua permissão.",
  },
  {
    value: "insideProject",
    label: "Só dentro da pasta do projeto",
    help: "Comandos e arquivos da pasta do projeto passam sozinhos. Qualquer arquivo fora dela pergunta a você.",
  },
  {
    value: "everything",
    label: "Permitir tudo",
    help: "Os guaxinins rodam comandos e mudam ou apagam arquivos, onde for, sem perguntar a você.",
  },
];

/** What the agents of the project may do without asking for permission. */
export function TrustToggle({ project }: { project: Project }) {
  const setPermissions = useSetPermissions(project.id);

  return (
    <fieldset className="form trust">
      <legend>Permissões dos guaxinins</legend>
      {CHOICES.map(({ value, label, help }) => (
        <label key={value}>
          <input
            type="radio"
            name={`permissions-${project.id}`}
            checked={project.permissions === value}
            disabled={setPermissions.isPending}
            onChange={() => setPermissions.mutate(value)}
          />
          <span>
            {label}
            <small>{help}</small>
          </span>
        </label>
      ))}
      {setPermissions.error && (
        <p className="error" role="alert">
          {setPermissions.error.message}
        </p>
      )}
    </fieldset>
  );
}
