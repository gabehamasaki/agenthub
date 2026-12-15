import type { FileChange } from "../../../types/file-change";
import type { ToolKind } from "../../../types/tool-kind";

export type TaskFailure =
  | { code: "interrupted" | "refused" | "limitReached" | "programNotFound" | "loginRequired" }
  | { code: "modelUnavailable" | "unexpected"; detail: string };

export type Task = {
  id: string;
  projectId: string;
  assigneeId: string;
  /** `null` when the user assigned it. */
  delegatorId: string | null;
  description: string;
} & (
  | { status: "queued" | "running" | "waiting" | "done" | "cancelled" }
  | { status: "failed"; failure: TaskFailure }
);

export interface PlanStep {
  text: string;
  status: "pending" | "inProgress" | "completed";
}

export type Entry = { id: string; projectId: string; agentId: string; taskId: string } & (
  | { kind: "text"; text: string }
  | {
      kind: "tool";
      toolKind: ToolKind;
      title: string;
      status: "running" | "completed" | "failed";
      changes: FileChange[];
    }
  | { kind: "chatLost" }
  | { kind: "handoff"; note: string }
  | { kind: "plan"; steps: PlanStep[] }
);
