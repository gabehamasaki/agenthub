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
    <form
      className="form project-team"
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
          <label>
            Nome do time
            <input value={newName} onChange={(event) => setNewName(event.target.value)} />
          </label>
          <div className="actions">
            <button type="submit" className="button primary" disabled={changeTeam.isPending}>
              Criar time
            </button>
            <button type="button" className="button" onClick={() => choose(current)}>
              Cancelar
            </button>
          </div>
        </>
      )}
      {others && others.length > 0 && (
        <small>
          Também trabalha em {others.map(({ name }) => name).join(", ")}. Mudanças nos guaxinins
          valem em todas as salas.
        </small>
      )}
      {changeTeam.error && (
        <p className="error" role="alert">
          {changeTeam.error.message}
        </p>
      )}
    </form>
  );
}
