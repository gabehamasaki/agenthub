import { useState } from "react";
import { useAgents } from "../features/agents/api/agents";
import { useContextUsage } from "../features/agents/api/context-usage";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { AgentForm } from "../features/agents/components/agent-form";
import { OrgChart } from "../features/agents/components/org-chart";
import { TeamOnboarding } from "../features/agents/components/team-onboarding";
import type { Project } from "../features/projects/api/projects";
import { ProjectTeam } from "../features/projects/components/project-team";
import { AgentPanel } from "./agent-panel";

const NEW_AGENT = "new";

interface TeamViewProps {
  project: Project;
  liveAgents: LiveAgent[];
}

export function TeamView({ project, liveAgents }: TeamViewProps) {
  const agents = useAgents(project.teamId);
  const contextUsage = useContextUsage();
  const [panel, setPanel] = useState<string | null>(null);
  const selected = agents.data?.find((agent) => agent.id === panel);
  const live = liveAgents.filter(({ projectId }) => projectId === project.id);
  const context = contextUsage.data?.filter(({ projectId }) => projectId === project.id) ?? [];
  const error = agents.error ?? contextUsage.error;

  return (
    <>
      <main className="stage">
        <ProjectTeam project={project} />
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
        <OrgChart
          agents={agents.data ?? []}
          liveAgents={live}
          contextUsage={context}
          selectedId={panel}
          onSelect={setPanel}
        />
        <button type="button" className="button primary" onClick={() => setPanel(NEW_AGENT)}>
          Adicionar guaxinim
        </button>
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
