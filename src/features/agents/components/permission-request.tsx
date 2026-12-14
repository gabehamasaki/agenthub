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

interface PermissionRequestProps {
  projectId: string;
  agentId: string;
  agentName: string;
  permission: Permission;
}

export function PermissionRequest({ projectId, agentId, agentName, permission }: PermissionRequestProps) {
  const answer = useAnswerPermission(projectId, agentId);
  const { toolKind, title, detail, options } = permission;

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
          {title !== detail && <p>{title}</p>}
        </div>
      </header>
      {detail && <pre>{detail}</pre>}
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
      </div>
      {answer.error && (
        <p className="error" role="alert">
          {answer.error.message}
        </p>
      )}
    </section>
  );
}
