import { Button } from "hamasakis-ui/button";
import { Notice } from "hamasakis-ui/notice";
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
    <div className="flex flex-col gap-3">
      <p>Este projeto não tem README.md. {ceo.name} pode ler a pasta e escrever um.</p>
      {assignTask.error && <Notice variant="error">{assignTask.error.message}</Notice>}
      <Button
        type="button"
        className="self-start"
        disabled={assignTask.isPending}
        onClick={() =>
          assignTask.mutate("Escreva o README.md deste projeto. Use a skill readme.", {
            onSuccess: onAsked,
          })
        }
      >
        Pedir o README a {ceo.name}
      </Button>
    </div>
  );
}
