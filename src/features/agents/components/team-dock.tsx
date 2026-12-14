import type { Agent } from "../types/agent";
import type { LiveAgent } from "../types/live-agent";
import { describeActivity } from "../utils/describe-activity";
import { Face } from "./face";

interface TeamDockProps {
  agents: Agent[];
  /** Only from the project on screen. */
  liveAgents: LiveAgent[];
  /** The room where each agent busy elsewhere is working. */
  awayIn: ReadonlyMap<string, string>;
  selectedId: string | null;
  onSelect: (agentId: string) => void;
  onHire: () => void;
}

function dockState(live: LiveAgent | undefined) {
  if (live?.permissions.length) return "asking";
  if (live && live.activity.type !== "idle") return "working";
  return "free";
}

/** The whole team in sight, wherever each one is in the room. */
export function TeamDock({ agents, liveAgents, awayIn, selectedId, onSelect, onHire }: TeamDockProps) {
  return (
    <div className="team-dock" role="group" aria-label="Time">
      {agents.map((agent) => {
        const live = liveAgents.find(({ agentId }) => agentId === agent.id);
        const status = describeActivity(live, awayIn.get(agent.id));
        const description = `${agent.name}, ${agent.roleTitle}: ${status}`;
        return (
          <button
            key={agent.id}
            type="button"
            aria-pressed={agent.id === selectedId}
            aria-label={description}
            title={description}
            data-provider={agent.provider}
            data-state={dockState(live)}
            onClick={() => onSelect(agent.id)}
          >
            <Face outfit={agent.outfit} />
            <span>{agent.name}</span>
          </button>
        );
      })}
      <button type="button" className="hire" title="Contratar guaxinim" onClick={onHire}>
        <strong aria-hidden="true">+</strong>
        <span>Contratar</span>
      </button>
    </div>
  );
}
