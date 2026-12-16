export interface Meeting {
  id: string;
  projectId: string;
  topic: string;
  isOpen: boolean;
  round: number;
  /** A draft while the meeting is open, the approved ones once it is closed. */
  minutes: string | null;
  /** The CEO is still writing the minutes. */
  writingMinutes: boolean;
  participantIds: string[];
}

export interface MeetingMessage {
  /** `null` when the owner spoke. */
  agentId: string | null;
  round: number;
  body: string;
}

export interface Person {
  id: string;
  name: string;
  roleTitle: string;
  outfit: string;
  /** Runs the meeting and closes each round with a summary. */
  isCeo: boolean;
}
