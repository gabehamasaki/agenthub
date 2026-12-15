import type { CSSProperties } from "react";
import type { Person } from "../types/meeting";

/** A steady color for each person, so the messages of one read as a group at a glance. */
export function colorOf(id: string): CSSProperties {
  const hue = [...id].reduce((sum, letter) => (sum * 31 + letter.charCodeAt(0)) % 360, 7);
  return { "--who": `hsl(${hue} 60% 55%)` } as CSSProperties;
}

export function Avatar({ person }: { person: Person | undefined }) {
  return (
    <span className="work-avatar meeting-avatar" aria-hidden="true">
      {person && (
        <span className="face" style={{ backgroundImage: `url("/sprites/characters/${person.outfit}.png")` }} />
      )}
    </span>
  );
}
