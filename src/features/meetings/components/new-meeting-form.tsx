import { useState } from "react";
import { useOpenMeeting } from "../api/meetings";
import type { Meeting, Person } from "../types/meeting";

interface NewMeetingFormProps {
  projectId: string;
  people: Person[];
  onOpened: (meeting: Meeting) => void;
}

export function NewMeetingForm({ projectId, people, onOpened }: NewMeetingFormProps) {
  const open = useOpenMeeting(projectId);
  const [topic, setTopic] = useState("");
  const [left, setLeft] = useState<Set<string>>(new Set());
  const invited = people.filter(({ id }) => !left.has(id));

  function toggle(id: string) {
    const next = new Set(left);
    if (!next.delete(id)) next.add(id);
    setLeft(next);
  }

  return (
    <form
      className="form meeting-form"
      onSubmit={(event) => {
        event.preventDefault();
        open.mutate({ topic, participantIds: invited.map(({ id }) => id) }, { onSuccess: onOpened });
      }}
    >
      <label>
        Pauta
        <input value={topic} onChange={(event) => setTopic(event.target.value)} placeholder="O que vamos decidir?" />
      </label>
      <fieldset>
        <legend>Quem participa</legend>
        {people.map(({ id, name }) => (
          <label key={id} className="meeting-guest">
            <input type="checkbox" checked={!left.has(id)} onChange={() => toggle(id)} />
            {name}
          </label>
        ))}
      </fieldset>
      {open.error && <p className="error">{open.error.message}</p>}
      <button type="submit" className="button" disabled={open.isPending}>
        Abrir reunião
      </button>
    </form>
  );
}
