import { Checkbox } from "hamasakis-ui/checkbox";
import { Notice } from "hamasakis-ui/notice";
import { type Project, useSetResumesAfterLimit } from "../api/projects";

/** Whether the agents wait for the plan's usage limit to reset and go on by themselves. */
export function ResumeAfterLimit({ project }: { project: Project }) {
  const setResumes = useSetResumesAfterLimit(project.id);

  return (
    <div className="flex flex-col gap-3">
      <label className="flex cursor-pointer items-start gap-2.5">
        <Checkbox
          checked={project.resumesAfterLimit}
          disabled={setResumes.isPending}
          onCheckedChange={(checked) => setResumes.mutate(checked === true)}
        />
        <span className="flex flex-col">
          Voltar sozinho quando o limite do plano renovar
          <small className="text-soft">
            Desligado: ao esgotar o limite, a tarefa para e avisa. Você pede de novo quando quiser.
          </small>
        </span>
      </label>
      {setResumes.error && <Notice variant="error">{setResumes.error.message}</Notice>}
    </div>
  );
}
