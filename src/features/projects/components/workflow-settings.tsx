import { Checkbox } from "hamasakis-ui/checkbox";
import { Notice } from "hamasakis-ui/notice";
import type { Project } from "../api/projects";
import { useAutoMerge, useSetAutoMerge, useSetWorkflowEnabled, useWorkflowEnabled } from "../api/workflow";

/** The v2 flow of the project: each card runs in a worktree of its own, then gates and review. */
export function WorkflowSettings({ project }: { project: Project }) {
  const workflow = useWorkflowEnabled(project.id);
  const setWorkflow = useSetWorkflowEnabled(project.id);
  const autoMerge = useAutoMerge(project.id);
  const setAutoMerge = useSetAutoMerge(project.id);
  const error = workflow.error ?? setWorkflow.error ?? autoMerge.error ?? setAutoMerge.error;

  return (
    <div className="flex flex-col gap-3">
      <label className="flex cursor-pointer items-start gap-2.5">
        <Checkbox
          checked={workflow.data === true}
          disabled={workflow.isPending || setWorkflow.isPending}
          onCheckedChange={(checked) => setWorkflow.mutate(checked === true)}
        />
        <span className="flex flex-col">
          Trabalhar cada card numa worktree
          <small className="text-soft">
            Cada tarefa de um card roda numa cópia isolada do projeto. Ao terminar, os gates rodam, o
            agente corrige o que falhar e o trabalho vai para a sua revisão. A pasta precisa ser um
            repositório git com pelo menos um commit.
          </small>
        </span>
      </label>
      <label className="flex cursor-pointer items-start gap-2.5">
        <Checkbox
          checked={autoMerge.data === true}
          disabled={workflow.data !== true || autoMerge.isPending || setAutoMerge.isPending}
          onCheckedChange={(checked) => setAutoMerge.mutate(checked === true)}
        />
        <span className="flex flex-col">
          Mesclar sozinho os cards autônomos
          <small className="text-soft">
            Só cards no modo autônomo, depois dos gates. Os outros esperam a sua aprovação.
          </small>
        </span>
      </label>
      {error && <Notice variant="error">{error.message}</Notice>}
    </div>
  );
}
