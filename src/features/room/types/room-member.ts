import type { ReactNode } from "react";

/** A team in the building, with a sign of what they work on. */
export interface TeamArea {
  id: string;
  sign: string;
  /** They manage someone of the team. */
  directors: RoomMember[];
  staff: RoomMember[];
}

export type Mood =
  | "thinking"
  | "reading"
  | "editing"
  | "searching"
  | "running"
  | "testing"
  | "browsing"
  | "tidying"
  | "working"
  | "handingOff"
  | "resting"
  | "waitingLimit"
  | "asking";

export interface RoomMember {
  id: string;
  name: string;
  roleTitle: string;
  outfit: string;
  provider: string;
  isWorking: boolean;
  isAsking: boolean;
  /** Left the desk for a break because its chat got full. */
  isResting: boolean;
  /** Sits at the meeting table: the owner is in a meeting with them. */
  isInMeeting?: boolean;
  /** What the member is doing now, in the words shown to the user. */
  status: string;
  /** Picks the picture of the balloon over the head while working. */
  mood: Mood;
  /** Shown on the plate, next to the name. */
  badge?: ReactNode;
}
