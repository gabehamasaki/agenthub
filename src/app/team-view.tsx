import { useAgents } from "../features/agents/api/agents";
import { useCeo } from "../features/agents/api/ceo";
import { useContextUsage } from "../features/agents/api/context-usage";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { ContextRing } from "../features/agents/components/context-ring";
import { AgentForm } from "../features/agents/components/agent-form";
import { OrgChart } from "../features/agents/components/org-chart";
import { TeamDock } from "../features/agents/components/team-dock";
import { describeActivity } from "../features/agents/utils/describe-activity";
import type { Project } from "../features/projects/api/projects";
import { Room } from "../features/room/components/room";
import type { RoomMember } from "../features/room/types/room-member";
import { AgentPanel } from "./agent-panel";
import { Hiring } from "./hiring";

const NEW_AGENT = "new";

export type TeamPage = "room" | "orgChart";

interface TeamViewProps {
  project: Project;
  page: TeamPage;
  /** From every project: an agent works on one at a time. */
  liveAgents: LiveAgent[];
  projects: Project[];
  /** The agent on screen, or the form for a new one. */
  panel: string | null;
  onPanelChange: (panel: string | null) => void;
  onOpenDocument: (path: string) => void;
}

export function TeamView({
  project,
  page,
  liveAgents,
  projects,
  panel,
  onPanelChange: setPanel,
  onOpenDocument,
}: TeamViewProps) {
  const agents = useAgents(project.teamId);
  const ceo = useCeo();
  const contextUsage = useContextUsage();
  const everyone = ceo.data && agents.data ? [ceo.data, ...agents.data] : [];
  const selected = everyone.find((agent) => agent.id === panel);
  const live = liveAgents.filter(({ projectId }) => projectId === project.id);
  const context = contextUsage.data?.filter(({ projectId }) => projectId === project.id) ?? [];
  const awayIn = new Map(
    liveAgents
      .filter(({ projectId }) => projectId !== project.id)
      .map(({ agentId, projectId }) => {
        const room = projects.find(({ id }) => id === projectId);
        return [agentId, room?.name ?? "ao lado"];
      }),
  );
  const members = everyone.map((agent): RoomMember => {
    const current = live.find(({ agentId }) => agentId === agent.id);
    return {
      id: agent.id,
      name: agent.name,
      roleTitle: agent.roleTitle,
      outfit: agent.outfit,
      provider: agent.provider,
      isWorking: current !== undefined && current.activity.type !== "idle",
      isAsking: current !== undefined && current.permissions.length > 0,
      status: describeActivity(current, awayIn.get(agent.id)),
      badge: <ContextRing usage={context.find(({ agentId }) => agentId === agent.id)} />,
    };
  });
  const error = ceo.error ?? agents.error ?? contextUsage.error;

  // Whoever has no manager in the team answers to the CEO.
  const chart = everyone.map((agent) =>
    agent.teamId ? { ...agent, reportsTo: agent.reportsTo ?? ceo.data?.id ?? null } : agent,
  );

  const { data: boss } = ceo;
  const hiring = boss && agents.data && (
    <Hiring
      project={project}
      ceo={boss}
      team={agents.data}
      isCeoWorking={members.some(({ id, isWorking }) => id === boss.id && isWorking)}
      isOffered={agents.data.length === 0 && panel === null}
      onAsked={() => setPanel(boss.id)}
    />
  );

  function toggle(agentId: string) {
    setPanel(panel === agentId ? null : agentId);
  }

  return (
    <>
      <main className="stage">
        {error && <p className="error app-error">{error.message}</p>}
        {page === "orgChart" && (
          <div className="stage-scroll">
            <OrgChart
              agents={chart}
              liveAgents={live}
              awayIn={awayIn}
              contextUsage={context}
              selectedId={panel}
              onSelect={setPanel}
            />
            {hiring}
          </div>
        )}
        {page === "room" && <div className="stage-notice">{hiring}</div>}
        {page === "room" && members.length > 0 && (
          <Room key={project.teamId} members={members} selectedId={panel} onSelect={setPanel} />
        )}
        {everyone.length > 0 && (
          <TeamDock
            agents={everyone}
            liveAgents={live}
            awayIn={awayIn}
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
          usage={context.find(({ agentId }) => agentId === selected.id)}
          onOpenDocument={onOpenDocument}
          onClose={() => setPanel(null)}
        />
      )}
    </>
  );
}
