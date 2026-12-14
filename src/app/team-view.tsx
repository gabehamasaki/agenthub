import { useAgents } from "../features/agents/api/agents";
import { useContextUsage } from "../features/agents/api/context-usage";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { ContextRing } from "../features/agents/components/context-ring";
import { AgentForm } from "../features/agents/components/agent-form";
import { OrgChart } from "../features/agents/components/org-chart";
import { TeamDock } from "../features/agents/components/team-dock";
import { TeamOnboarding } from "../features/agents/components/team-onboarding";
import { describeActivity } from "../features/agents/utils/describe-activity";
import type { Project } from "../features/projects/api/projects";
import { Room } from "../features/room/components/room";
import type { RoomMember } from "../features/room/types/room-member";
import { AgentPanel } from "./agent-panel";

const NEW_AGENT = "new";

export type TeamPage = "room" | "orgChart";

interface TeamViewProps {
  project: Project;
  page: TeamPage;
  liveAgents: LiveAgent[];
  /** The agent on screen, or the form for a new one. */
  panel: string | null;
  onPanelChange: (panel: string | null) => void;
  onOpenDocument: (path: string) => void;
}

export function TeamView({
  project,
  page,
  liveAgents,
  panel,
  onPanelChange: setPanel,
  onOpenDocument,
}: TeamViewProps) {
  const agents = useAgents(project.teamId);
  const contextUsage = useContextUsage();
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

  const isEmpty = agents.data?.length === 0;
  const isChartOpen = page === "orgChart" && !isEmpty;

  const onboarding = (
    <TeamOnboarding projectId={project.id} teamId={project.teamId} isTeamEmpty={isEmpty} />
  );

  function toggle(agentId: string) {
    setPanel(panel === agentId ? null : agentId);
  }

  return (
    <>
      <main className="stage">
        {error && <p className="error app-error">{error.message}</p>}
        {(isEmpty || isChartOpen) && (
          <div className="stage-scroll">
            {isEmpty && <h1 className="empty">A sala está vazia. Monte o time com um agente ou à mão.</h1>}
            {isEmpty && onboarding}
            {isChartOpen && (
              <OrgChart
                agents={agents.data ?? []}
                liveAgents={live}
                contextUsage={context}
                selectedId={panel}
                onSelect={setPanel}
              />
            )}
          </div>
        )}
        {agents.data && !isEmpty && <div className="stage-notice">{onboarding}</div>}
        {page === "room" && members.length > 0 && (
          <Room key={project.teamId} members={members} selectedId={panel} onSelect={setPanel} />
        )}
        {agents.data && (
          <TeamDock
            agents={agents.data}
            liveAgents={live}
            selectedId={panel}
            onSelect={toggle}
            onHire={() => toggle(NEW_AGENT)}
          />
        )}
      </main>
      {panel === NEW_AGENT && (
        <section className="window agent-panel" aria-label="Contratar guaxinim">
          <header className="window-title panel-title">
            <h2>Contratar guaxinim</h2>
            <button type="button" className="close" aria-label="Fechar painel" onClick={() => setPanel(null)}>
              ×
            </button>
          </header>
          <div className="panel-form">
            <AgentForm
              key={project.teamId}
              teamId={project.teamId}
              team={agents.data ?? []}
              onSaved={(agent) => setPanel(agent.id)}
            />
          </div>
        </section>
      )}
      {selected && (
        <AgentPanel
          key={selected.id}
          projectId={project.id}
          agent={selected}
          team={agents.data ?? []}
          live={live.find(({ agentId }) => agentId === selected.id)}
          usedTokens={context.find(({ agentId }) => agentId === selected.id)?.usedTokens ?? 0}
          onOpenDocument={onOpenDocument}
          onClose={() => setPanel(null)}
        />
      )}
    </>
  );
}
