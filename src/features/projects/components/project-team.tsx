import { Button } from "hamasakis-ui/button";
import { Field, Form, Input } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { useState } from "react";
import { type Project, useProjects } from "../api/projects";
import { type TeamChoice, useChangeTeam } from "../api/teams";
import { TeamSelect } from "./team-select";

/** Shows which team works on the project and lets the user change it. */
export function ProjectTeam({ project }: { project: Project }) {
  const projects = useProjects();
  const changeTeam = useChangeTeam(project.id);
  const [newName, setNewName] = useState<string | null>(null);
  const current: TeamChoice = { type: "existing", id: project.teamId };
  const others = projects.data?.filter(
    ({ id, teamId }) => teamId === project.teamId && id !== project.id,
  );

  function choose(choice: TeamChoice) {
    changeTeam.reset();
    if (choice.type === "new") {
      setNewName("");
      return;
    }
    setNewName(null);
    if (choice.id !== project.teamId) changeTeam.mutate(choice);
  }

  return (
    <Form
      className="project-team"
      onSubmit={(event) => {
        event.preventDefault();
        if (newName === null) return;
        changeTeam.mutate({ type: "new", name: newName }, { onSuccess: () => setNewName(null) });
      }}
    >
      <TeamSelect
        label="Time desta sala"
        value={newName === null ? current : { type: "new", name: newName }}
        disabled={changeTeam.isPending}
        onChange={choose}
      />
      {newName !== null && (
        <>
          <Field label="Nome do time">
            <Input value={newName} onChange={(event) => setNewName(event.target.value)} />
          </Field>
          <div className="flex gap-2">
            <Button type="submit" variant="primary" disabled={changeTeam.isPending}>
              Criar time
            </Button>
            <Button type="button" onClick={() => choose(current)}>
              Cancelar
            </Button>
          </div>
        </>
      )}
      {others && others.length > 0 && (
        <small className="text-soft">
          Também trabalha em {others.map(({ name }) => name).join(", ")}. Mudanças nos guaxinins
          valem em todas as salas.
        </small>
      )}
      {changeTeam.error && <Notice variant="error">{changeTeam.error.message}</Notice>}
    </Form>
  );
}
