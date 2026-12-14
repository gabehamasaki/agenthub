import type { Agent } from "../features/agents/types/agent";
import { useAssignTask } from "../features/conversation/api/conversation";

interface ReadmeRequestProps {
  projectId: string;
  ceo: Agent;
  onAsked: () => void;
}

export function ReadmeRequest({ projectId, ceo, onAsked }: ReadmeRequestProps) {
  const assignTask = useAssignTask(projectId, ceo.id);

  return (
    <div className="form">
      <p>Este projeto não tem README.md. {ceo.name} pode ler a pasta e escrever um.</p>
      {assignTask.error && (
        <p className="error" role="alert">
          {assignTask.error.message}
        </p>
      )}
      <button
        type="button"
        className="button"
        disabled={assignTask.isPending}
        onClick={() =>
          assignTask.mutate("Escreva o README.md deste projeto. Use a skill readme.", {
            onSuccess: onAsked,
          })
        }
      >
        Pedir o README a {ceo.name}
      </button>
    </div>
  );
}
