import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { type Project, useCreateProject } from "../api/projects";
import type { TeamChoice } from "../api/teams";
import { TeamSelect } from "./team-select";

interface ProjectFormProps {
  onCreated: (project: Project) => void;
  onCancel?: () => void;
}

export function ProjectForm({ onCreated, onCancel }: ProjectFormProps) {
  const createProject = useCreateProject();
  const [path, setPath] = useState("");
  const [name, setName] = useState("");
  const [team, setTeam] = useState<TeamChoice>({ type: "new", name: "" });

  async function chooseDirectory() {
    const directory = await open({ directory: true, title: "Pasta do projeto" });
    if (!directory) return;
    setPath(directory);
    if (!name) setName(directory.split("/").pop() ?? "");
  }

  return (
    <form
      className="form"
      onSubmit={(event) => {
        event.preventDefault();
        // A team without a name of its own is called after the project.
        const chosen = team.type === "new" ? { ...team, name: team.name.trim() || name } : team;
        createProject.mutate({ name, path, team: chosen }, { onSuccess: onCreated });
      }}
    >
      <label>
        Pasta
        <span className="field-row">
          <input
            value={path}
            onChange={(event) => setPath(event.target.value)}
            placeholder="/home/voce/projeto"
            spellCheck={false}
          />
          <button type="button" className="button" onClick={chooseDirectory}>
            Procurar
          </button>
        </span>
      </label>
      <label>
        Nome
        <input value={name} onChange={(event) => setName(event.target.value)} />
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
      {createProject.error && (
        <p className="error" role="alert">
          {createProject.error.message}
        </p>
      )}
      <div className="actions">
        <button type="submit" className="button primary" disabled={createProject.isPending}>
          Criar projeto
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
