import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { type Project, useCreateProject } from "../api/projects";

interface ProjectFormProps {
  onCreated: (project: Project) => void;
  onCancel?: () => void;
}

export function ProjectForm({ onCreated, onCancel }: ProjectFormProps) {
  const createProject = useCreateProject();
  const [path, setPath] = useState("");
  const [name, setName] = useState("");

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
        createProject.mutate({ name, path }, { onSuccess: onCreated });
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
