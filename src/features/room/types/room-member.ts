import type { ReactNode } from "react";

/** A team in the building, with a sign of what they work on. */
export interface TeamArea {
  id: string;
  sign: string;
  /** They manage someone of the team. */
  directors: RoomMember[];
  staff: RoomMember[];
}

export interface RoomMember {
  id: string;
  name: string;
  roleTitle: string;
  outfit: string;
  provider: string;
  isWorking: boolean;
  isAsking: boolean;
  /** What the member is doing now, in the words shown to the user. */
  status: string;
  /** Shown on the plate, next to the name. */
  badge?: ReactNode;
}
