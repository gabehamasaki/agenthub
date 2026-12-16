import { useState } from "react";

export type Sound = "click" | "sent" | "approval" | "finished" | "failed" | "paused" | "resumed" | "meeting";

interface Note {
  /** Frequency in Hz. */
  hz: number;
  /** Seconds after the sound starts. */
  at: number;
  length: number;
}

// Square waves, like the pixel art: short, with a quick fade so they never click or tire.
const NOTES: Record<Sound, Note[]> = {
  click: [{ hz: 880, at: 0, length: 0.03 }],
  sent: [
    { hz: 523, at: 0, length: 0.06 },
    { hz: 784, at: 0.06, length: 0.08 },
  ],
  approval: [
    { hz: 659, at: 0, length: 0.09 },
    { hz: 659, at: 0.14, length: 0.09 },
  ],
  finished: [
    { hz: 523, at: 0, length: 0.09 },
    { hz: 659, at: 0.09, length: 0.09 },
    { hz: 784, at: 0.18, length: 0.09 },
    { hz: 1047, at: 0.27, length: 0.18 },
  ],
  failed: [
    { hz: 330, at: 0, length: 0.12 },
    { hz: 220, at: 0.12, length: 0.22 },
  ],
  paused: [
    { hz: 440, at: 0, length: 0.1 },
    { hz: 349, at: 0.1, length: 0.16 },
  ],
  resumed: [
    { hz: 349, at: 0, length: 0.08 },
    { hz: 523, at: 0.08, length: 0.14 },
  ],
  meeting: [
    { hz: 784, at: 0, length: 0.1 },
    { hz: 988, at: 0.12, length: 0.1 },
    { hz: 784, at: 0.3, length: 0.1 },
    { hz: 988, at: 0.42, length: 0.16 },
  ],
};

const STORAGE_KEY = "sound";
const DEFAULT_VOLUME = 0.5;
/** The notes are loud on a square wave: this keeps full volume comfortable. */
const MAX_GAIN = 0.15;

export interface SoundSettings {
  enabled: boolean;
  /** From 0 to 1. */
  volume: number;
}

export function readSoundSettings(): SoundSettings {
  try {
    const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "null") as Partial<SoundSettings> | null;
    return {
      enabled: saved?.enabled ?? true,
      volume: typeof saved?.volume === "number" ? Math.min(1, Math.max(0, saved.volume)) : DEFAULT_VOLUME,
    };
  } catch {
    return { enabled: true, volume: DEFAULT_VOLUME };
  }
}

export function useSoundSettings() {
  const [settings, setSettings] = useState(readSoundSettings);

  function change(next: SoundSettings) {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    setSettings(next);
  }

  return [settings, change] as const;
}

let context: AudioContext | null = null;

export function playSound(sound: Sound) {
  const { enabled, volume } = readSoundSettings();
  if (!enabled || volume === 0) return;
  context ??= new AudioContext();
  if (context.state === "suspended") void context.resume();

  const start = context.currentTime;
  for (const { hz, at, length } of NOTES[sound]) {
    const oscillator = context.createOscillator();
    const gain = context.createGain();
    oscillator.type = "square";
    oscillator.frequency.value = hz;
    gain.gain.setValueAtTime(volume * MAX_GAIN, start + at);
    gain.gain.exponentialRampToValueAtTime(0.0001, start + at + length);
    oscillator.connect(gain).connect(context.destination);
    oscillator.start(start + at);
    oscillator.stop(start + at + length);
  }
}

/** One listener for every button, so that components do not each play their own click. */
export function startClickSounds() {
  document.addEventListener("click", ({ target }) => {
    const button = target instanceof Element ? target.closest("button") : null;
    if (button && !button.disabled) playSound("click");
  });
}
