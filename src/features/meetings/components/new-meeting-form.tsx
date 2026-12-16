import { Button } from "hamasakis-ui/button";
import { Checkbox } from "hamasakis-ui/checkbox";
import { Field, Form, Input } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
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
    <Form
      className="meeting-form"
      onSubmit={(event) => {
        event.preventDefault();
        open.mutate({ topic, participantIds: invited.map(({ id }) => id) }, { onSuccess: onOpened });
      }}
    >
      <Field label="Pauta">
        <Input value={topic} onChange={(event) => setTopic(event.target.value)} placeholder="O que vamos decidir?" />
      </Field>
      <fieldset className="meeting-invites">
        <legend>
          Quem participa <small>{invited.length} de {people.length}</small>
        </legend>
        <ul>
          {ordered.map((person) => (
            <li key={person.id} style={colorOf(person.id)}>
              <label className="meeting-guest" data-locked={person.isCeo}>
                <Checkbox
                  checked={person.isCeo || !left.has(person.id)}
                  disabled={person.isCeo}
                  onCheckedChange={() => toggle(person.id)}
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
      {open.error && <Notice variant="error">{open.error.message}</Notice>}
      <Button type="submit" variant="primary" className="self-start" disabled={open.isPending}>
        Abrir reunião
      </Button>
    </Form>
  );
}
