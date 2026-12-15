import type { Memory } from "../api/project-knowledge";

export const BRAIN_WIDTH = 760;
export const BRAIN_HEIGHT = 440;
const DAY = 24 * 60 * 60 * 1000;
const RECENT_DAYS = 30;
/** Past this many consultations a note does not grow any more. */
const MOST_CONSULTED = 8;

/** A number between 0 and 1 that only depends on the text. */
function hashed(text: string, salt: number): number {
  let hash = 2166136261 ^ salt;
  for (const char of text) hash = Math.imul(hash ^ char.charCodeAt(0), 16777619);
  return (hash >>> 0) / 2 ** 32;
}

export interface Place {
  x: number;
  y: number;
}

/** Notes closer than this (labels included) are pushed apart. */
const MIN_DISTANCE = 84;
const SPREAD_ROUNDS = 60;

function startingPlace(title: string): Place {
  const angle = hashed(title, 1) * 2 * Math.PI;
  const reach = Math.sqrt(hashed(title, 2));
  return {
    x: BRAIN_WIDTH / 2 + Math.cos(angle) * reach * (BRAIN_WIDTH / 2 - 60),
    y: BRAIN_HEIGHT / 2 + Math.sin(angle) * reach * (BRAIN_HEIGHT / 2 - 50),
  };
}

function keepInside(place: Place): Place {
  return {
    x: Math.min(BRAIN_WIDTH - 50, Math.max(50, place.x)),
    y: Math.min(BRAIN_HEIGHT - 40, Math.max(40, place.y)),
  };
}

/** Linked notes are drawn this close, when there is room. */
const LINK_DISTANCE = 150;
/** The share of the gap that a link closes in each round. */
const PULL = 0.15;

function move(place: Place, dx: number, dy: number): Place {
  return keepInside({ x: place.x + dx, y: place.y + dy });
}

/**
 * Each note starts where its title says, so it stays put when others come and go. Then the notes
 * that link to each other are pulled closer and the ones that landed on top of each other are
 * pushed apart. The result only depends on the titles and the links.
 */
export function placesOf(titles: string[], links: [string, string][] = []): Map<string, Place> {
  const sorted = [...titles].sort();
  const places = sorted.map(startingPlace);
  const index = new Map(sorted.map((title, position) => [title, position]));
  const pairs = links.flatMap(([from, to]): [number, number][] => {
    const [a, b] = [index.get(from), index.get(to)];
    return a === undefined || b === undefined || a === b ? [] : [[a, b]];
  });
  for (let round = 0; round < SPREAD_ROUNDS; round++) {
    for (const [a, b] of pairs) {
      const dx = places[b].x - places[a].x;
      const dy = places[b].y - places[a].y;
      const distance = Math.hypot(dx, dy);
      if (distance <= LINK_DISTANCE) continue;
      const pull = ((distance - LINK_DISTANCE) * PULL) / distance;
      places[a] = move(places[a], dx * pull, dy * pull);
      places[b] = move(places[b], -dx * pull, -dy * pull);
    }
    for (let i = 0; i < places.length; i++) {
      for (let j = i + 1; j < places.length; j++) {
        const dx = places[j].x - places[i].x;
        const dy = places[j].y - places[i].y;
        const distance = Math.hypot(dx, dy);
        if (distance >= MIN_DISTANCE) continue;
        // Two notes in the very same spot are separated along a direction their titles pick.
        const angle = distance === 0 ? hashed(sorted[i] + sorted[j], 4) * 2 * Math.PI : Math.atan2(dy, dx);
        const push = (MIN_DISTANCE - distance) / 2;
        places[i] = move(places[i], -Math.cos(angle) * push, -Math.sin(angle) * push);
        places[j] = move(places[j], Math.cos(angle) * push, Math.sin(angle) * push);
      }
    }
  }
  return new Map(sorted.map((title, position) => [title, places[position]]));
}

/** Pixels of the side of the note's square: the more it is consulted, the bigger. */
export function sizeOf(memory: Memory): number {
  return 14 + Math.min(memory.recallCount, MOST_CONSULTED) * 3;
}

const AGENT_COLORS = ["var(--claude)", "var(--antigravity)", "var(--code-key)", "var(--code-value)"];

/** Who wrote notes, in a fixed order: the owner first, then the agents by name. */
export function authorsOf(memories: Memory[]): (string | null)[] {
  const agents = [...new Set(memories.flatMap(({ author }) => (author === null ? [] : [author])))].sort();
  const hasOwner = memories.some(({ author }) => author === null);
  return hasOwner ? [null, ...agents] : agents;
}

/** The owner has one color, and each agent another: they repeat only past four agents. */
export function colorOfAuthor(author: string | null, authors: (string | null)[]): string {
  if (author === null) return "var(--lamp)";
  const agents = authors.filter((name) => name !== null);
  return AGENT_COLORS[agents.indexOf(author) % AGENT_COLORS.length];
}

export interface BrainStats {
  total: number;
  consultedRecently: number;
  neverConsulted: number;
}

export function statsOf(memories: Memory[], now: number): BrainStats {
  const since = now - RECENT_DAYS * DAY;
  return {
    total: memories.length,
    consultedRecently: memories.filter(({ lastRecalledAt }) => lastRecalledAt && Date.parse(lastRecalledAt) >= since)
      .length,
    neverConsulted: memories.filter(({ recallCount }) => recallCount === 0).length,
  };
}

export { RECENT_DAYS };
