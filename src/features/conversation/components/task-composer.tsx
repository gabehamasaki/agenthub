import { useState } from "react";
import { useAssignTask } from "../api/conversation";

interface TaskComposerProps {
  projectId: string;
  agentId: string;
  agentName: string;
  onAssigned: () => void;
}

export function TaskComposer({ projectId, agentId, agentName, onAssigned }: TaskComposerProps) {
  const assignTask = useAssignTask(projectId, agentId);
  const [description, setDescription] = useState("");

  function submit() {
    if (assignTask.isPending) return;
    assignTask.mutate(description, {
      onSuccess: () => {
        setDescription("");
        onAssigned();
      },
    });
  }

  return (
    <form
      className="form composer"
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
    >
      {assignTask.error && (
        <p className="error" role="alert">
          {assignTask.error.message}
        </p>
      )}
      <textarea
        rows={3}
        aria-label={`Tarefa para ${agentName}`}
        placeholder={`O que ${agentName} deve fazer?`}
        value={description}
        onChange={(event) => setDescription(event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
          event.preventDefault();
          submit();
        }}
      />
      <button type="submit" className="button primary" disabled={assignTask.isPending}>
        Enviar tarefa
      </button>
    </form>
  );
}
