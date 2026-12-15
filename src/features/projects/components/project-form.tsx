import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { type Project, useCloneProject, useCreateProject } from "../api/projects";
import type { TeamChoice } from "../api/teams";
import { TeamSelect } from "./team-select";

interface ProjectFormProps {
  onCreated: (project: Project) => void;
  onCancel?: () => void;
}

// O seletor devolve `\` no Windows; sem isso o nome virava o caminho inteiro ("D:\\Projeto").
function folderName(path: string): string {
  return path.split(/[\\/]+/).filter(Boolean).pop() ?? "";
}

export function ProjectForm({ onCreated, onCancel }: ProjectFormProps) {
  const createProject = useCreateProject();
  const cloneProject = useCloneProject();
  const [isCloning, setIsCloning] = useState(false);
  const [url, setUrl] = useState("");
  const [path, setPath] = useState("");
  const [name, setName] = useState("");
  const [team, setTeam] = useState<TeamChoice>({ type: "new", name: "" });

  const request = isCloning ? cloneProject : createProject;

  async function chooseDirectory() {
    const directory = await open({
      directory: true,
      title: isCloning ? "Onde clonar o repositório" : "Pasta do projeto",
    });
    if (!directory) return;
    setPath(directory);
    if (!name && !isCloning) setName(folderName(directory));
  }

  return (
    <form
      className="form"
      onSubmit={(event) => {
        event.preventDefault();
        // A team without a name of its own is called after the project.
        const chosen = team.type === "new" ? { ...team, name: team.name.trim() || name } : team;
        if (isCloning) {
          cloneProject.mutate({ url, parent: path, name, team: chosen }, { onSuccess: onCreated });
          return;
        }
        createProject.mutate({ name, path, team: chosen }, { onSuccess: onCreated });
      }}
    >
      <fieldset className="source">
        <legend>De onde vem o projeto</legend>
        <label>
          <input type="radio" checked={!isCloning} onChange={() => setIsCloning(false)} />
          Pasta que já existe
        </label>
        <label>
          <input type="radio" checked={isCloning} onChange={() => setIsCloning(true)} />
          Clonar de um repositório Git
        </label>
      </fieldset>
      {isCloning && (
        <label>
          Endereço do repositório
          <input
            value={url}
            onChange={(event) => setUrl(event.target.value)}
            placeholder="https://github.com/voce/projeto.git"
            spellCheck={false}
          />
        </label>
      )}
      <label>
        {isCloning ? "Clonar dentro de" : "Pasta"}
        <span className="field-row">
          <input
            value={path}
            onChange={(event) => setPath(event.target.value)}
            placeholder={isCloning ? "/home/voce/projetos" : "/home/voce/projeto"}
            spellCheck={false}
          />
          <button type="button" className="button" onClick={chooseDirectory}>
            Procurar
          </button>
        </span>
      </label>
      <label>
        Nome
        <input
          value={name}
          onChange={(event) => setName(event.target.value)}
          placeholder={isCloning ? "Igual ao do repositório" : undefined}
        />
      </label>
      <TeamSelect label="Time" value={team} onChange={setTeam} />
      {team.type === "new" && (
        <label>
          Nome do time
          <input
            value={team.name}
            onChange={(event) => setTeam({ type: "new", name: event.target.value })}
            placeholder={name || "Igual ao do projeto"}
          />
        </label>
      )}
      {request.error && (
        <p className="error" role="alert">
          {request.error.message}
        </p>
      )}
      <div className="actions">
        <button type="submit" className="button primary" disabled={request.isPending}>
          {cloneProject.isPending ? "Clonando…" : "Criar projeto"}
        </button>
        {onCancel && (
          <button type="button" className="button" onClick={onCancel}>
            Cancelar
          </button>
        )}
      </div>
    </form>
  );
}
