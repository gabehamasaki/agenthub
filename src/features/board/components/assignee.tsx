import type { Person } from "../types/work-item";

export function Assignee({ person, fallback = "Sem responsável" }: { person: Person | undefined; fallback?: string }) {
  return (
    <span className="work-assignee" data-empty={!person}>
      <span className="work-avatar" aria-hidden="true">
        {person && (
          <span
            className="face"
            style={{ backgroundImage: `url("/sprites/characters/${person.outfit}.png")` }}
          />
        )}
      </span>
      <strong>{person?.name ?? fallback}</strong>
    </span>
  );
}
