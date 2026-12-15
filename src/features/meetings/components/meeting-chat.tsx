import { useState } from "react";
import { Markdown } from "../../../components/markdown";
import {
  useApproveMinutes,
  useMeetingMessages,
  useRequestMinutes,
  useSayInMeeting,
} from "../api/meetings";
import type { Meeting, Person } from "../types/meeting";

interface MeetingChatProps {
  meeting: Meeting;
  projectId: string;
  people: Person[];
  onOpenDocument: (path: string) => void;
}

export function MeetingChat({ meeting, projectId, people, onOpenDocument }: MeetingChatProps) {
  const messages = useMeetingMessages(meeting.id);
  const say = useSayInMeeting(projectId, meeting.id);
  const requestMinutes = useRequestMinutes(projectId, meeting.id);
  const approve = useApproveMinutes(projectId, meeting.id);
  const [text, setText] = useState("");
  const nameOf = (agentId: string | null) =>
    agentId === null ? "Você" : (people.find(({ id }) => id === agentId)?.name ?? "Alguém que saiu");
  const error = messages.error ?? say.error ?? requestMinutes.error ?? approve.error;

  return (
    <>
      <h2 className="window-title">
        {meeting.topic} <small>Rodada {meeting.round}</small>
      </h2>
      <ol className="meeting-messages">
        {(messages.data ?? []).map(({ agentId, round, body }, index) => (
          <li key={index} data-owner={agentId === null}>
            <strong>
              {nameOf(agentId)} <small>rodada {round}</small>
            </strong>
            <Markdown text={body} onOpenDocument={onOpenDocument} />
          </li>
        ))}
      </ol>
      {meeting.minutes && (
        <section className="meeting-minutes" aria-label="Ata">
          <h3>{meeting.isOpen ? "Ata para aprovar" : "Ata aprovada"}</h3>
          <Markdown text={meeting.minutes} onOpenDocument={onOpenDocument} />
          {meeting.isOpen && (
            <button type="button" className="button" disabled={approve.isPending} onClick={() => approve.mutate({})}>
              Aprovar ata e passar ao time
            </button>
          )}
        </section>
      )}
      {error && <p className="error">{error.message}</p>}
      {meeting.isOpen && (
        <form
          className="meeting-compose"
          onSubmit={(event) => {
            event.preventDefault();
            say.mutate({ text }, { onSuccess: () => setText("") });
          }}
        >
          <textarea
            value={text}
            onChange={(event) => setText(event.target.value)}
            placeholder="Fale com o CEO e os diretores"
            rows={3}
          />
          <div className="meeting-actions">
            <button type="submit" className="button" disabled={say.isPending || !text.trim()}>
              Enviar
            </button>
            <button
              type="button"
              className="button"
              disabled={requestMinutes.isPending}
              onClick={() => requestMinutes.mutate({})}
            >
              Encerrar e pedir a ata
            </button>
          </div>
        </form>
      )}
    </>
  );
}
