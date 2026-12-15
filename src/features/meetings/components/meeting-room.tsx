import { useState } from "react";
import { useRefetchAfterTask } from "../../../lib/use-refetch-after-task";
import { useMeetings } from "../api/meetings";
import type { Person } from "../types/meeting";
import { MeetingChat } from "./meeting-chat";
import { NewMeetingForm } from "./new-meeting-form";

const MEETINGS_KEY = ["meetings"];
const MESSAGES_KEY = ["meetingMessages"];

interface MeetingRoomProps {
  projectId: string;
  people: Person[];
  onOpenDocument: (path: string) => void;
}

/** `null` while nothing is chosen; `"new"` for the form of a new meeting. */
type Chosen = string | "new" | null;

export function MeetingRoom({ projectId, people, onOpenDocument }: MeetingRoomProps) {
  const meetings = useMeetings(projectId);
  const [chosen, setChosen] = useState<Chosen>(null);
  useRefetchAfterTask(MEETINGS_KEY);
  useRefetchAfterTask(MESSAGES_KEY);
  const all = meetings.data ?? [];
  const current = all.find(({ id }) => id === chosen) ?? null;
  const isCreating = chosen === "new" || (chosen === null && !meetings.isPending && all.length === 0);

  return (
    <main className="meeting-room">
      <aside className="meeting-list">
        <button type="button" className="button" onClick={() => setChosen("new")}>
          Nova reunião
        </button>
        <ul>
          {all.map(({ id, topic, isOpen }) => (
            <li key={id}>
              <button type="button" aria-current={id === chosen ? "true" : undefined} onClick={() => setChosen(id)}>
                {topic}
                <small>{isOpen ? "Em andamento" : "Encerrada"}</small>
              </button>
            </li>
          ))}
        </ul>
      </aside>
      <section className="window meeting-stage">
        {meetings.error && <p className="error">{meetings.error.message}</p>}
        {isCreating && (
          <NewMeetingForm projectId={projectId} people={people} onOpened={({ id }) => setChosen(id)} />
        )}
        {current && (
          <MeetingChat
            key={current.id}
            meeting={current}
            projectId={projectId}
            people={people}
            onOpenDocument={onOpenDocument}
          />
        )}
        {!isCreating && !current && <p>Escolha uma reunião ou abra uma nova.</p>}
      </section>
    </main>
  );
}
