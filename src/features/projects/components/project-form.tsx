import { open } from "@tauri-apps/plugin-dialog";
import { Button } from "hamasakis-ui/button";
import { Field, Form, Input } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { RadioGroup } from "hamasakis-ui/radio-group";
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
    <Form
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
      <div role="group" aria-labelledby="project-source" className="flex flex-col gap-1">
        <span id="project-source" className="font-semibold">
          De onde vem o projeto
        </span>
        <RadioGroup
          value={isCloning ? "clone" : "folder"}
          onValueChange={(value) => setIsCloning(value === "clone")}
          options={[
            { value: "folder", label: "Pasta que já existe" },
            { value: "clone", label: "Clonar de um repositório Git" },
          ]}
        />
      </div>
      {isCloning && (
        <Field label="Endereço do repositório">
          <Input
            value={url}
            onChange={(event) => setUrl(event.target.value)}
            placeholder="https://github.com/voce/projeto.git"
            spellCheck={false}
          />
        </Field>
      )}
      <Field label={isCloning ? "Clonar dentro de" : "Pasta"}>
        <span className="flex gap-2">
          <Input
            value={path}
            onChange={(event) => setPath(event.target.value)}
            placeholder={isCloning ? "/home/voce/projetos" : "/home/voce/projeto"}
            spellCheck={false}
          />
          <Button type="button" className="shrink-0" onClick={chooseDirectory}>
            Procurar
          </Button>
        </span>
      </Field>
      <Field label="Nome">
        <Input
          value={name}
          onChange={(event) => setName(event.target.value)}
          placeholder={isCloning ? "Igual ao do repositório" : undefined}
        />
      </Field>
      <TeamSelect label="Time" value={team} onChange={setTeam} />
      {team.type === "new" && (
        <Field label="Nome do time">
          <Input
            value={team.name}
            onChange={(event) => setTeam({ type: "new", name: event.target.value })}
            placeholder={name || "Igual ao do projeto"}
          />
        </Field>
      )}
      {request.error && <Notice variant="error">{request.error.message}</Notice>}
      <div className="flex gap-2">
        <Button type="submit" variant="primary" disabled={request.isPending}>
          {cloneProject.isPending ? "Clonando…" : "Criar projeto"}
        </Button>
        {onCancel && (
          <Button type="button" onClick={onCancel}>
            Cancelar
          </Button>
        )}
      </div>
    </Form>
  );
}
