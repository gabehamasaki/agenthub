import { Plan } from "hamasakis-ui/chat/plan";
import type { Task } from "hamasakis-ui/chat/task-list";
import type { PlanStep } from "../types/conversation";

const STATUSES: Record<PlanStep["status"], Task["status"]> = {
  pending: "pending",
  inProgress: "running",
  completed: "done",
};

export function PlanSteps({ steps }: { steps: PlanStep[] }) {
  return (
    <Plan
      title="Passos"
      steps={steps.map(({ text, status }) => ({ label: text, status: STATUSES[status] }))}
    />
  );
}
