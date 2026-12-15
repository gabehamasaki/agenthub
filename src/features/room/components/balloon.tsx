import { PixelIcon, type PixelIconName } from "../../../components/pixel-icon";
import type { Mood } from "../types/room-member";

/** What pops out of the balloon, a few at a time, so that a glance tells what is going on. */
const LOOKS: Record<Exclude<Mood, "thinking" | "asking">, { icon: PixelIconName; sparks: string[] }> = {
  reading: { icon: "book", sparks: ["📖", "👀"] },
  editing: { icon: "pencil", sparks: ["✏️", "✨"] },
  searching: { icon: "magnifier", sparks: ["🔍", "❔"] },
  running: { icon: "terminal", sparks: ["⚡", "💨"] },
  testing: { icon: "flask", sparks: ["🧪", "🫧"] },
  browsing: { icon: "globe", sparks: ["🌐", "📡"] },
  tidying: { icon: "box", sparks: ["📦", "🧹"] },
  working: { icon: "gear", sparks: ["⚙️", "🔧"] },
  handingOff: { icon: "note", sparks: ["📝", "💌"] },
  resting: { icon: "clock", sparks: ["💤", "☕"] },
  waitingLimit: { icon: "clock", sparks: ["⏳", "💤"] },
};

const THINKING_SPARKS = ["💭", "💡"];

export function Balloon({ mood, status }: { mood: Mood; status: string }) {
  if (mood === "asking") {
    return (
      <span className="balloon" data-mood={mood}>
        <strong>!</strong>
        <span>{status}</span>
      </span>
    );
  }
  const look = mood === "thinking" ? undefined : LOOKS[mood];
  return (
    <span className="balloon" data-mood={mood}>
      {look ? <PixelIcon name={look.icon} /> : <Dots />}
      <span>{status}</span>
      <span className="sparks" aria-hidden="true">
        {(look?.sparks ?? THINKING_SPARKS).map((spark) => (
          <span key={spark}>{spark}</span>
        ))}
      </span>
    </span>
  );
}

function Dots() {
  return (
    <span className="dots" aria-hidden="true">
      <i />
      <i />
      <i />
    </span>
  );
}
