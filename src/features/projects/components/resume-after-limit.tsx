import { type Project, useSetResumesAfterLimit } from "../api/projects";

/** Whether the agents wait for the plan's usage limit to reset and go on by themselves. */
export function ResumeAfterLimit({ project }: { project: Project }) {
  const setResumes = useSetResumesAfterLimit(project.id);

  return (
    <div className="form trust">
      <label>
        <input
          type="checkbox"
          checked={project.resumesAfterLimit}
          disabled={setResumes.isPending}
          onChange={(event) => setResumes.mutate(event.target.checked)}
        />
        <span>
          Voltar sozinho quando o limite do plano renovar
          <small>
            Desligado: ao esgotar o limite, a tarefa para e avisa. Você pede de novo quando quiser.
          </small>
        </span>
      </label>
      {setResumes.error && (
        <p className="error" role="alert">
          {setResumes.error.message}
        </p>
      )}
    </div>
  );
}
