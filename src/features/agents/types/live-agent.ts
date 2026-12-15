import type { FileChange } from "../../../types/file-change";
import type { ToolKind } from "../../../types/tool-kind";

export type Activity =
  | { type: "idle" }
  | { type: "thinking" }
  | { type: "usingTool"; toolKind: ToolKind; title: string }
  | { type: "writingHandoff" }
  /** Swapped its full chat and is on a break until the next one starts. */
  | { type: "resting" }
  /** The plan ran out of usage; the agent asks again by itself at `retryAtMs`. */
  | { type: "waitingForLimit"; retryAtMs: number };

export type PermissionKind = "allowOnce" | "allowAlways" | "rejectOnce" | "rejectAlways";

export interface PermissionOption {
  id: string;
  label: string;
  kind: PermissionKind;
}

export interface Permission {
  id: number;
  toolKind: ToolKind;
  title: string;
  detail: string | null;
  /** What the files would look like, when the agent wants to change them. */
  changes: FileChange[];
  options: PermissionOption[];
}

export interface LiveAgent {
  /** Identifies the agent in that project. */
  id: string;
  projectId: string;
  agentId: string;
  activity: Activity;
  permissions: Permission[];
}
