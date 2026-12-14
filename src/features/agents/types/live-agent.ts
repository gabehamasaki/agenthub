export type Activity =
  | { type: "idle" }
  | { type: "thinking" }
  | { type: "usingTool"; title: string }
  | { type: "writingHandoff" };

export type PermissionKind = "allowOnce" | "allowAlways" | "rejectOnce" | "rejectAlways";

export interface PermissionOption {
  id: string;
  label: string;
  kind: PermissionKind;
}

export interface Permission {
  id: number;
  title: string;
  detail: string | null;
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
