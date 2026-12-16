import { Button } from "hamasakis-ui/button";
import { Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Fragment, useEffect, useRef, useState } from "react";
import { Markdown } from "../../../components/markdown";
import { splitChoices } from "../../../utils/choices";
import {
  useApproveMinutes,
  useCloseMeeting,
  useMeetingMessages,
  useRequestMinutes,
  useSayInMeeting,
} from "../api/meetings";
import type { Meeting, MeetingMessage, Person } from "../types/meeting";
import { Avatar } from "./avatar";
import { MessageCard } from "./message-card";

interface MeetingChatProps {
  meeting: Meeting;
  projectId: string;
  people: Person[];
  onOpenDocument: (path: string) => void;
}

/** The CEO closes a round with the last thing said in it. */
function isRoundSummary(messages: MeetingMessage[], index: number, ceo: Person | undefined) {
  const { agentId, round } = messages[index];
  return agentId !== null && agentId === ceo?.id && messages.findLastIndex((other) => other.round === round) === index;
}

export function MeetingChat({ meeting, projectId, people, onOpenDocument }: MeetingChatProps) {
  const messages = useMeetingMessages(meeting.id);
  const say = useSayInMeeting(projectId, meeting.id);
  const requestMinutes = useRequestMinutes(projectId, meeting.id);
  const approve = useApproveMinutes(projectId, meeting.id);
  const close = useCloseMeeting(projectId, meeting.id);
  const [text, setText] = useState("");
  const end = useRef<HTMLDivElement>(null);
  // The minutes are stored as the CEO's last message too; they show once, in their own card.
  const said = (messages.data ?? []).filter(({ body }) => !meeting.minutes || body.trim() !== meeting.minutes.trim());
  const ceo = people.find(({ isCeo }) => isCeo);
  const guests = meeting.participantIds.flatMap((id) => people.find((person) => person.id === id) ?? []);
  const last = said.at(-1);
  const isWaiting = meeting.isOpen && last !== undefined && last.agentId === null;
  const error = messages.error ?? say.error ?? requestMinutes.error ?? approve.error ?? close.error;

  useEffect(() => {
    end.current?.scrollIntoView({ block: "end" });
  }, [said.length, meeting.minutes]);

  function send(message: string) {
    say.mutate({ text: message }, { onSuccess: () => setText("") });
  }

  return (
    <>
      <header className="meeting-head">
        <h2 className="meeting-title">{meeting.topic}</h2>
        <ul className="meeting-guests" aria-label="Participantes">
          {guests.map((person) => (
            <li key={person.id} title={`${person.name}, ${person.roleTitle}`}>
              <Avatar person={person} />
            </li>
          ))}
          <li className="meeting-round">{meeting.isOpen ? `Rodada ${meeting.round}` : "Encerrada"}</li>
        </ul>
      </header>
      <div className="meeting-scroll">
        <ol className="meeting-messages">
          {said.map((message, index) => {
            const person = people.find(({ id }) => id === message.agentId);
            const isLast = index === said.length - 1;
            const { text: body, choices } = person?.isCeo ? splitChoices(message.body) : { text: message.body, choices: [] };
            return (
              <Fragment key={index}>
                {message.round !== said[index - 1]?.round && (
                  <li className="meeting-divider" role="separator">
                    Rodada {message.round}
                  </li>
                )}
                <MessageCard
                  person={person}
                  isOwner={message.agentId === null}
                  isSummary={isRoundSummary(said, index, ceo)}
                  text={body}
                  choices={isLast && meeting.isOpen && !meeting.minutes ? choices : []}
                  onChoose={({ label }) => send(label)}
                  onOpenDocument={onOpenDocument}
                />
              </Fragment>
            );
          })}
          {isWaiting && (
            <li className="meeting-waiting" aria-live="polite">
              {ceo?.name ?? "O CEO"} está conduzindo a rodada…
            </li>
          )}
        </ol>
        {meeting.minutes && (
          <section className="meeting-minutes" aria-label="Ata">
            <header>
              <h3>Ata da reunião</h3>
              <span className="meeting-tag" data-approved={!meeting.isOpen}>
                {meeting.isOpen ? "Para aprovar" : "Aprovada"}
              </span>
            </header>
            <Markdown text={meeting.minutes} onOpenDocument={onOpenDocument} />
            {meeting.isOpen && (
              <footer>
                <Button type="button" variant="primary" disabled={approve.isPending} onClick={() => approve.mutate({})}>
                  Aprovar e passar ao time
                </Button>
                <Button type="button" disabled={close.isPending} onClick={() => close.mutate({})}>
                  Encerrar sem passar ao time
                </Button>
                <small>Para pedir ajustes, escreva abaixo.</small>
              </footer>
            )}
          </section>
        )}
        <div ref={end} />
      </div>
      {error && <Notice variant="error">{error.message}</Notice>}
      {meeting.isOpen && (
        <form
          className="meeting-compose"
          onSubmit={(event) => {
            event.preventDefault();
            send(text);
          }}
          onKeyDown={(event) => {
            if (event.key !== "Enter" || !(event.ctrlKey || event.metaKey) || !text.trim()) return;
            event.preventDefault();
            send(text);
          }}
        >
          <Textarea
            value={text}
            onChange={(event) => setText(event.target.value)}
            placeholder="Fale com o CEO e os diretores (Ctrl+Enter envia)"
            rows={2}
          />
          <div className="meeting-actions">
            <Button type="submit" variant="primary" disabled={say.isPending || !text.trim()}>
              Enviar
            </Button>
            <Button
              type="button"
              disabled={requestMinutes.isPending || meeting.writingMinutes}
              onClick={() => requestMinutes.mutate({})}
            >
              {requestMinutes.isPending || meeting.writingMinutes ? "Gerando a ata…" : "Encerrar e pedir a ata"}
            </Button>
            {!meeting.minutes && (
              <Button type="button" disabled={close.isPending} onClick={() => close.mutate({})}>
                Encerrar sem ata
              </Button>
            )}
          </div>
        </form>
      )}
    </>
  );
}
