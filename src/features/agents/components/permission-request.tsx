import { useAnswerPermission } from "../api/live-agents";
import type { Permission, PermissionKind } from "../types/live-agent";

const OPTION_LABELS: Record<PermissionKind, string> = {
  allowOnce: "Permitir uma vez",
  allowAlways: "Permitir sempre",
  rejectOnce: "Negar",
  rejectAlways: "Negar sempre",
};

interface PermissionRequestProps {
  projectId: string;
  agentId: string;
  agentName: string;
  permission: Permission;
}

export function PermissionRequest({ projectId, agentId, agentName, permission }: PermissionRequestProps) {
  const answer = useAnswerPermission(projectId, agentId);
  const { title, detail, options } = permission;

  return (
    <section className="permission" aria-label={`Permissão para ${agentName}`}>
      <p>
        <strong>{agentName} pede permissão:</strong> {title}
      </p>
      {detail && detail !== title && <pre>{detail}</pre>}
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
