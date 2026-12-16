import { useState } from "react";
import { useOpenMeeting } from "../api/meetings";
import type { Meeting, Person } from "../types/meeting";
import { Avatar, colorOf } from "./avatar";

interface NewMeetingFormProps {
  projectId: string;
  people: Person[];
  onOpened: (meeting: Meeting) => void;
}

export function NewMeetingForm({ projectId, people, onOpened }: NewMeetingFormProps) {
  const open = useOpenMeeting(projectId);
  const [topic, setTopic] = useState("");
  const [left, setLeft] = useState<Set<string>>(new Set());
  const ordered = [...people].sort((a, b) => Number(b.isCeo) - Number(a.isCeo));
  const invited = ordered.filter(({ id, isCeo }) => isCeo || !left.has(id));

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
      <fieldset className="meeting-invites">
        <legend>
          Quem participa <small>{invited.length} de {people.length}</small>
        </legend>
        <ul>
          {ordered.map((person) => (
            <li key={person.id} style={colorOf(person.id)}>
              <label className="meeting-guest" data-locked={person.isCeo}>
                <input
                  type="checkbox"
                  checked={person.isCeo || !left.has(person.id)}
                  disabled={person.isCeo}
                  onChange={() => toggle(person.id)}
                />
                <Avatar person={person} />
                <span className="meeting-guest-name">
                  <strong>{person.name}</strong>
                  <small>{person.roleTitle}</small>
                </span>
                {person.isCeo && <span className="meeting-tag">Obrigatório</span>}
              </label>
            </li>
          ))}
        </ul>
      </fieldset>
      {open.error && <p className="error">{open.error.message}</p>}
      <button type="submit" className="button" disabled={open.isPending}>
        Abrir reunião
      </button>
    </form>
  );
}
