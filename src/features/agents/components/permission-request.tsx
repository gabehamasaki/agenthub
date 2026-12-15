import type { ReactNode } from "react";
import { FileDiff } from "../../../components/file-diff";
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

  return (
    <section className="permission" aria-label={`Permissão para ${agentName}`}>
      <header>
        <strong className="alert-mark" aria-hidden="true">
          !
        </strong>
        <div>
          <strong>
            {agentName} {REQUESTS[toolKind]}
          </strong>
          {!repeats(title, detail) && <p title={title}>{title}</p>}
          {othersWaiting > 0 && (
            <small>
              {othersWaiting === 1 ? "Mais 1 pedido na espera" : `Mais ${othersWaiting} pedidos na espera`}
            </small>
          )}
        </div>
      </header>
      {changes.length > 0
        ? changes.map((change, index) => <FileDiff key={index} change={change} />)
        : detail && <pre>{detail}</pre>}
      <div className="actions">
        {options.map((option) => (
          <button
            key={option.id}
            type="button"
            className={option.kind === "allowOnce" ? "button primary" : "button"}
            title={option.label}
            disabled={answer.isPending}
            onClick={() => answer.mutate({ permissionId: permission.id, optionId: option.id })}
          >
            {OPTION_LABELS[option.kind]}
          </button>
        ))}
        {children}
      </div>
      {answer.error && (
        <p className="error" role="alert">
          {answer.error.message}
        </p>
      )}
    </section>
  );
}
