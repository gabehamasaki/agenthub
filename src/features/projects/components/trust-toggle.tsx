import { Notice } from "hamasakis-ui/notice";
import { RadioGroup } from "hamasakis-ui/radio-group";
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
    <div role="group" aria-labelledby={`permissions-${project.id}`} className="flex flex-col gap-2">
      <span id={`permissions-${project.id}`} className="font-semibold">
        Permissões dos guaxinins
      </span>
      <RadioGroup
        name={`permissions-${project.id}`}
        value={project.permissions}
        onValueChange={(value) => setPermissions.mutate(value as Permissions)}
        options={CHOICES.map(({ value, label, help }) => ({
          value,
          disabled: setPermissions.isPending,
          label: (
            <span className="flex flex-col">
              {label}
              <small className="text-soft">{help}</small>
            </span>
          ),
        }))}
      />
      {setPermissions.error && <Notice variant="error">{setPermissions.error.message}</Notice>}
    </div>
  );
}
