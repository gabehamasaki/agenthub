import { useState } from "react";
import { usePlaybooks, useRunPlaybook } from "../api/work-items";

export function PlaybookRunner({ projectId }: { projectId: string }) {
  const playbooks = usePlaybooks();
  const run = useRunPlaybook(projectId);
  const [playbookId, setPlaybookId] = useState("");
  const [subject, setSubject] = useState("");
  const chosen = playbookId || playbooks.data?.[0]?.id || "";
  if (!playbooks.data?.length) return null;

  return (
    <form
      className="playbook-runner"
      onSubmit={(event) => {
        event.preventDefault();
        run.mutate({ playbookId: chosen, subject }, { onSuccess: () => setSubject("") });
      }}
    >
      <label className="field">
        Playbook
        <select value={chosen} onChange={(event) => setPlaybookId(event.target.value)}>
          {playbooks.data.map(({ id, title, steps }) => (
            <option key={id} value={id}>
              /{id} · {title} ({steps} cards)
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        Sobre o quê?
        <input value={subject} onChange={(event) => setSubject(event.target.value)} required />
      </label>
      <button type="submit" className="button" disabled={run.isPending || subject.trim() === ""}>
        Criar os cards
      </button>
      {run.error && <p className="error">{run.error.message}</p>}
    </form>
  );
}
