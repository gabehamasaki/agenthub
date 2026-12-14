import { useState } from "react";
import { useAgents } from "../features/agents/api/agents";
import { useContextUsage } from "../features/agents/api/context-usage";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { ContextRing } from "../features/agents/components/context-ring";
import { AgentForm } from "../features/agents/components/agent-form";
import { OrgChart } from "../features/agents/components/org-chart";
import { TeamOnboarding } from "../features/agents/components/team-onboarding";
import { describeActivity } from "../features/agents/utils/describe-activity";
import type { Project } from "../features/projects/api/projects";
import { ProjectTeam } from "../features/projects/components/project-team";
import { Room } from "../features/room/components/room";
import type { RoomMember } from "../features/room/types/room-member";
import { AgentPanel } from "./agent-panel";

const NEW_AGENT = "new";

interface TeamViewProps {
  project: Project;
  liveAgents: LiveAgent[];
}

export function TeamView({ project, liveAgents }: TeamViewProps) {
  const agents = useAgents(project.teamId);
  const contextUsage = useContextUsage();
  const [isChartOpen, setIsChartOpen] = useState(false);
  const [panel, setPanel] = useState<string | null>(null);
  const selected = agents.data?.find((agent) => agent.id === panel);
  const live = liveAgents.filter(({ projectId }) => projectId === project.id);
  const context = contextUsage.data?.filter(({ projectId }) => projectId === project.id) ?? [];
  const members = (agents.data ?? []).map((agent): RoomMember => {
    const current = live.find(({ agentId }) => agentId === agent.id);
    const usage = context.find(({ agentId }) => agentId === agent.id);
    return {
      id: agent.id,
      name: agent.name,
      roleTitle: agent.roleTitle,
      outfit: agent.outfit,
      provider: agent.provider,
      isWorking: current !== undefined && current.activity.type !== "idle",
      isAsking: current !== undefined && current.permissions.length > 0,
      status: describeActivity(current),
      badge: <ContextRing usedTokens={usage?.usedTokens ?? 0} limitTokens={agent.contextLimitTokens} />,
    };
  });
  const error = agents.error ?? contextUsage.error;

  return (
    <>
      <main className="stage">
        <div className="stage-tools">
          <ProjectTeam project={project} />
          {members.length > 0 && (
            <button
              type="button"
              className="button"
              aria-pressed={isChartOpen}
              onClick={() => setIsChartOpen(!isChartOpen)}
            >
              Organograma
            </button>
          )}
          <button type="button" className="button primary" onClick={() => setPanel(NEW_AGENT)}>
            Adicionar guaxinim
          </button>
        </div>
        {error && <p className="error">{error.message}</p>}
        {agents.data?.length === 0 && (
          <p className="empty">A sala está vazia. Monte o time com um agente ou à mão.</p>
        )}
        {agents.data && (
          <TeamOnboarding
            projectId={project.id}
            teamId={project.teamId}
            isTeamEmpty={agents.data.length === 0}
          />
        )}
        {isChartOpen && (
          <OrgChart
            agents={agents.data ?? []}
            liveAgents={live}
            contextUsage={context}
            selectedId={panel}
            onSelect={setPanel}
          />
        )}
        {!isChartOpen && members.length > 0 && (
          <Room key={project.teamId} members={members} selectedId={panel} onSelect={setPanel} />
        )}
      </main>
      {panel === NEW_AGENT && (
        <section className="window agent-panel">
          <h2 className="window-title">Novo guaxinim</h2>
          <AgentForm
            key={project.teamId}
            teamId={project.teamId}
            team={agents.data ?? []}
            onSaved={(agent) => setPanel(agent.id)}
          />
        </section>
      )}
      {selected && (
        <AgentPanel
          key={selected.id}
          projectId={project.id}
          agent={selected}
          team={agents.data ?? []}
          live={live.find(({ agentId }) => agentId === selected.id)}
          onClose={() => setPanel(null)}
        />
      )}
    </>
  );
}
