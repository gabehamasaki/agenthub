import type { ReactNode } from "react";

export type CharacterOutfit = "leader" | "dev" | "qa" | "designer";

export interface RoomMember {
  id: string;
  name: string;
  roleTitle: string;
  outfit: CharacterOutfit;
  provider: string;
  isWorking: boolean;
  isAsking: boolean;
  /** What the member is doing now, in the words shown to the user. */
  status: string;
  /** Shown on the plate, next to the name. */
  badge?: ReactNode;
}
