import { useProjects, useSetCycleCostCap } from "../../projects/api/projects";
import { useAssignTask } from "../api/conversation";
import type { Task } from "../types/conversation";

/** How a note that the app wrote when a cycle hit its cost limit begins. */
export const LIMIT_NOTICE = "Parei o ciclo";

/** Raises the project's cost limit by half and sends the request again. */
export function ContinueOverLimit({ task }: { task: Task }) {
  const projects = useProjects();
  const setCap = useSetCycleCostCap(task.projectId);
  const assignTask = useAssignTask(task.projectId, task.assigneeId);
  const cap = projects.data?.find(
    ({ id }) => id === task.projectId,
  )?.cycleCostCapMicros;
  if (cap === null || cap === undefined) return null;

  return (
    <button
      type="button"
      className="button"
      disabled={setCap.isPending || assignTask.isPending}
      onClick={() =>
        setCap.mutate(Math.round(cap * 1.5), {
          onSuccess: () => assignTask.mutate(task.description),
        })
      }
    >
      Continuar com o limite 50% maior
    </button>
  );
}
