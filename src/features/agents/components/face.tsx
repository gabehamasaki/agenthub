import type { Outfit } from "../types/agent";

/** The raccoon from the chest up, cut from the first frame of its sprite. */
export function Face({ outfit }: { outfit: Outfit }) {
  return (
    <span
      className="face"
      style={{ backgroundImage: `url("/sprites/characters/${outfit}.png")` }}
      aria-hidden="true"
    />
  );
}
