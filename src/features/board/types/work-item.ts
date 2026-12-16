export type WorkItemKind = "epic" | "story" | "task" | "subtask" | "bug";
export type WorkItemStatus = "backlog" | "todo" | "inProgress" | "testing" | "readyToDeploy" | "done";

export interface WorkItem {
  id: string;
  projectId: string;
  /** Unique in the project, shown as `#12`. */
  number: number;
  kind: WorkItemKind;
  title: string;
  description: string;
  status: WorkItemStatus;
  parentId: string | null;
  assigneeId: string | null;
  /** Null when the user created it. */
  reporterId: string | null;
  /** Null while the card waits for a tester. */
  testedById: string | null;
}

export interface WorkItemDraft {
  kind: WorkItemKind;
  title: string;
  description: string;
  parentId: string | null;
  assigneeId: string | null;
}

export interface WorkItemEdit {
  title: string;
  description: string;
  status: WorkItemStatus;
  assigneeId: string | null;
}

/** Someone who can take a card: the team of the project and the CEO. */
export interface Person {
  id: string;
  name: string;
  /** The sprite of the raccoon, shown next to the cards it holds. */
  outfit: string;
}

/** A document of a card, such as a PRD or a TDD, written in Markdown. */
export interface Attachment {
  id: string;
  workItemId: string;
  name: string;
  content: string;
  /** Null when the user wrote it. */
  authorId: string | null;
}

/** A note on a card, such as what an agent did to fix a bug. */
export interface Comment {
  id: string;
  workItemId: string;
  /** Null when the user wrote it. */
  authorId: string | null;
  body: string;
  /** UTC, ISO 8601. */
  createdAt: string;
}

/** `itemId` waits for `dependsOnId` to be done. */
export interface Dependency {
  itemId: string;
  dependsOnId: string;
}

/** One card of the graph that the CEO proposes. `key` is how the others name it. */
export interface DagNode {
  key: string;
  kind: "epic" | "story" | "task" | "bug";
  title: string;
  description: string;
  assigneeId: string | null;
  /** Keys of the cards that must be done first. */
  dependsOn: string[];
  autonomy: "ask" | "plan" | "supervised" | "autonomous" | null;
}

export interface DagProposal {
  nodes: DagNode[];
}

/** A ready-made chain of cards, such as `bugfix`. */
export interface Playbook {
  id: string;
  title: string;
  steps: number;
}

export type Autonomy = "ask" | "plan" | "supervised" | "autonomous";

export interface WorkRun {
  id: string;
  agentId: string;
  status: string;
  branchName: string | null;
  fixAttempts: number;
}

/** How a card is worked on: its autonomy and the runs it had so far, newest last. */
export interface CardWorkflow {
  autonomy: Autonomy;
  runs: WorkRun[];
}
