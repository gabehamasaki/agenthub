import type { ReactNode } from "react";
import { CodeBlock } from "hamasakis-ui/chat/code-block";
import { DiffView } from "hamasakis-ui/chat/diff-view";
import { ToolApproval } from "hamasakis-ui/chat/tool-approval";
import { useAnswerPermission } from "../api/live-agents";
import type { ToolKind } from "../../../types/tool-kind";
import type { Permission, PermissionKind } from "../types/live-agent";

const OPTION_LABELS: Record<PermissionKind, string> = {
  allowOnce: "Permitir uma vez",
  allowAlways: "Permitir sempre",
  rejectOnce: "Negar",
  rejectAlways: "Negar sempre",
};

const REQUESTS: Record<ToolKind, string> = {
  read: "quer ler um arquivo",
  edit: "quer mudar um arquivo",
  delete: "quer apagar um arquivo",
  move: "quer mover um arquivo",
  search: "quer fazer uma busca",
  execute: "quer rodar um comando",
  fetch: "quer acessar a internet",
  other: "pede permissão",
};

/** The CLIs often repeat the command in the title, in one line and sometimes cut short. */
function repeats(title: string, detail: string | null): boolean {
  const compact = (text: string) => text.replace(/\s+/g, "");
  const start = compact(title).replace(/(\.{3}|…)$/, "");
  return detail !== null && compact(detail).startsWith(start);
}

interface PermissionRequestProps {
  projectId: string;
  agentId: string;
  agentName: string;
  permission: Permission;
  /** How many others wait behind this one. */
  othersWaiting: number;
  /** More answers, beside the ones that the agent offered. */
  children?: ReactNode;
}

export function PermissionRequest({
  projectId,
  agentId,
  agentName,
  permission,
  othersWaiting,
  children,
}: PermissionRequestProps) {
  const answer = useAnswerPermission(projectId, agentId);
  const { toolKind, title, detail, changes, options } = permission;
  const hasDetails = changes.length > 0 || detail !== null;

  return (
    <ToolApproval
      className="permission-card"
      name={repeats(title, detail) ? toolKind : title}
      description={`${agentName} ${REQUESTS[toolKind]}`}
      options={options.map(({ id, kind }) => ({
        id,
        label: OPTION_LABELS[kind],
        variant: kind === "allowOnce" ? "primary" : "default",
      }))}
      onChoose={(optionId) => answer.mutate({ permissionId: permission.id, optionId })}
      waiting={othersWaiting}
      pending={answer.isPending}
      error={answer.error?.message}
    >
      {hasDetails && (
        <div className="flex min-h-12 flex-1 flex-col overflow-auto">
          {changes.map((change, index) => (
            <DiffView key={index} file={change.path} oldText={change.oldText} newText={change.newText} />
          ))}
          {changes.length === 0 && detail && <CodeBlock code={detail} language="comando" />}
        </div>
      )}
      {children && <div className="flex flex-wrap justify-end">{children}</div>}
    </ToolApproval>
  );
}
