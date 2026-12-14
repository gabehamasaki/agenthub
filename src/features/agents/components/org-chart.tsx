import { type Agent, PROVIDER_LABELS } from "../types/agent";
import type { LiveAgent } from "../types/live-agent";

interface OrgChartProps {
  agents: Agent[];
  liveAgents: LiveAgent[];
  selectedId: string | null;
  onSelect: (agentId: string) => void;
  managerId?: string | null;
}

function describeActivity(live: LiveAgent | undefined): string {
  if (!live) return "Livre";
  if (live.permissions.length > 0) return "Precisa da sua permissão";
  switch (live.activity.type) {
    case "idle":
      return "Livre";
    case "thinking":
      return "Pensando";
    case "usingTool":
      return live.activity.title || "Usando uma ferramenta";
    case "writingHandoff":
      return "Anotando para o próximo chat";
  }
}

export function OrgChart({ managerId = null, ...props }: OrgChartProps) {
  const { agents, liveAgents, selectedId, onSelect } = props;
  const reports = agents.filter((agent) => agent.reportsTo === managerId);
  if (reports.length === 0) return null;

  return (
    <ul className="org-chart">
      {reports.map((agent) => {
        const live = liveAgents.find(({ id }) => id === agent.id);
        return (
          <li key={agent.id}>
            <button
              type="button"
              className="nameplate"
              data-provider={agent.provider}
              data-activity={live?.permissions.length ? "asking" : live?.activity.type}
              aria-pressed={agent.id === selectedId}
              title={PROVIDER_LABELS[agent.provider]}
              onClick={() => onSelect(agent.id)}
            >
              <strong>{agent.name}</strong>
              <span>{agent.roleTitle}</span>
              <span className="activity">{describeActivity(live)}</span>
            </button>
            <OrgChart {...props} managerId={agent.id} />
          </li>
        );
      })}
    </ul>
  );
}
