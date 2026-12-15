import { useAgents } from "../features/agents/api/agents";
import { useCeo } from "../features/agents/api/ceo";
import { useStartTask } from "../features/conversation/api/conversation";
import type { Project } from "../features/projects/api/projects";
import { ReviewPage } from "../features/review/components/review-page";

interface ReviewScreenProps {
  project: Project;
  /** Called once the review was handed to the agent, to go and see the answer. */
  onSent: (agentId: string) => void;
}

/** The review of a project, which its team and the CEO can receive as a task. */
export function ReviewScreen({ project, onSent }: ReviewScreenProps) {
  const team = useAgents(project.teamId);
  const ceo = useCeo();
  const startTask = useStartTask();
  const people = [...(team.data ?? []), ...(ceo.data ? [ceo.data] : [])].map(({ id, name, roleTitle }) => ({ id, name, roleTitle }));

  return (
    <ReviewPage
      key={project.id}
      projectId={project.id}
      people={people}
      isSending={startTask.isPending}
      sendError={startTask.error?.message}
      onSend={(agentId, description) =>
        startTask.mutate({ projectId: project.id, agentId, description }, { onSuccess: () => onSent(agentId) })
      }
    />
  );
}
