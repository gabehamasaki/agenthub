import { type Agent, PROVIDER_LABELS } from "../types/agent";

interface OrgChartProps {
  agents: Agent[];
  selectedId: string | null;
  onSelect: (agentId: string) => void;
  managerId?: string | null;
}

export function OrgChart({ agents, selectedId, onSelect, managerId = null }: OrgChartProps) {
  const reports = agents.filter((agent) => agent.reportsTo === managerId);
  if (reports.length === 0) return null;

  return (
    <ul className="org-chart">
      {reports.map((agent) => (
        <li key={agent.id}>
          <button
            type="button"
            className="nameplate"
            data-provider={agent.provider}
            aria-pressed={agent.id === selectedId}
            onClick={() => onSelect(agent.id)}
          >
            <strong>{agent.name}</strong>
            <span>{agent.roleTitle}</span>
            <span className="provider">{PROVIDER_LABELS[agent.provider]}</span>
          </button>
          <OrgChart
            agents={agents}
            selectedId={selectedId}
            onSelect={onSelect}
            managerId={agent.id}
          />
        </li>
      ))}
    </ul>
  );
}
