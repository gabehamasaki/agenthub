import { ProviderIcon } from "../../../components/provider-icon";
import { useModels } from "../api/models";
import { type Agent, PROVIDER_LABELS } from "../types/agent";
import type { ContextUsage } from "../types/context-usage";
import type { LiveAgent } from "../types/live-agent";
import { describeActivity } from "../utils/describe-activity";
import { ContextRing } from "./context-ring";
import { EFFORT_LABELS } from "./runner-picker";

interface OrgChartProps {
  agents: Agent[];
  /** Only from the project on screen, like `contextUsage`. */
  liveAgents: LiveAgent[];
  /** The room where each agent busy elsewhere is working. */
  awayIn: ReadonlyMap<string, string>;
  contextUsage: ContextUsage[];
  selectedId: string | null;
  onSelect: (agentId: string) => void;
  managerId?: string | null;
  /** The area of the manager, so that only who starts an area shows its name. */
  managerArea?: string | null;
}

export function OrgChart({ managerId = null, managerArea = null, ...props }: OrgChartProps) {
  const { agents, liveAgents, awayIn, contextUsage, selectedId, onSelect } = props;
  const reports = agents.filter((agent) => agent.reportsTo === managerId);
  if (reports.length === 0) return null;

  return (
    <ul className="org-chart">
      {reports.map((agent) => {
        const live = liveAgents.find(({ agentId }) => agentId === agent.id);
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
              <ContextRing usage={contextUsage.find(({ agentId }) => agentId === agent.id)} />
              {agent.area && agent.area !== managerArea && <span className="area-tag">{agent.area}</span>}
              <strong>{agent.name}</strong>
              <span>{agent.roleTitle}</span>
              <Engine agent={agent} />
              <span className="activity">{describeActivity(live, awayIn.get(agent.id))}</span>
            </button>
            <OrgChart {...props} managerId={agent.id} managerArea={agent.area} />
          </li>
        );
      })}
    </ul>
  );
}

/** The CLI, model and effort that run the agent. */
function Engine({ agent }: { agent: Agent }) {
  const models = useModels(agent.provider);
  const { model, provider } = agent;
  const name = model ? (models.data?.find(({ id }) => id === model.id)?.name ?? model.id) : "Modelo padrão";
  const effort = model?.effort ? (EFFORT_LABELS[model.effort] ?? model.effort).toLowerCase() : null;
  return (
    <span className="engine">
      <ProviderIcon provider={provider} label={PROVIDER_LABELS[provider]} />
      {effort ? `${name} · ${effort}` : name}
    </span>
  );
}
