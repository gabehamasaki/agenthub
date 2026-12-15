import { Markdown } from "../../../components/markdown";
import type { Choice } from "../../../utils/choices";
import type { Person } from "../types/meeting";
import { Avatar, colorOf } from "./avatar";

interface MessageCardProps {
  /** `undefined` when the owner spoke. */
  person: Person | undefined;
  isOwner: boolean;
  /** The CEO's closing of a round. */
  isSummary: boolean;
  text: string;
  choices: Choice[];
  onChoose: (choice: Choice) => void;
  onOpenDocument: (path: string) => void;
}

export function MessageCard({ person, isOwner, isSummary, text, choices, onChoose, onOpenDocument }: MessageCardProps) {
  return (
    <li
      className="meeting-message"
      data-owner={isOwner}
      data-summary={isSummary}
      style={person ? colorOf(person.id) : undefined}
    >
      {!isOwner && <Avatar person={person} />}
      <div className="meeting-bubble">
        <header>
          <strong>{isOwner ? "Você" : (person?.name ?? "Alguém que saiu")}</strong>
          {person && <small>{person.roleTitle}</small>}
          {isSummary && <span className="meeting-tag">Resumo da rodada</span>}
        </header>
        <Markdown text={text} onOpenDocument={onOpenDocument} />
        {choices.length > 0 && (
          <div className="meeting-choices" role="group" aria-label="Respostas sugeridas">
            {choices.map((choice) => (
              <button
                key={choice.label}
                type="button"
                className="button"
                data-recommended={choice.isRecommended}
                onClick={() => onChoose(choice)}
              >
                {choice.label}
                {choice.isRecommended && <small>recomendado</small>}
              </button>
            ))}
          </div>
        )}
      </div>
    </li>
  );
}
