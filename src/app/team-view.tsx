import { useState } from "react";
import { useAgents } from "../features/agents/api/agents";
import { useContextUsage } from "../features/agents/api/context-usage";
import { useLiveAgents } from "../features/agents/api/live-agents";
import { AgentForm } from "../features/agents/components/agent-form";
import { OrgChart } from "../features/agents/components/org-chart";
import { useConversationEvents } from "../features/conversation/api/conversation";
import { AgentPanel } from "./agent-panel";

const NEW_AGENT = "new";

export function TeamView({ projectId }: { projectId: string }) {
  useConversationEvents();
  const agents = useAgents(projectId);
  const liveAgents = useLiveAgents();
  const contextUsage = useContextUsage();
  const [panel, setPanel] = useState<string | null>(null);
  const selected = agents.data?.find((agent) => agent.id === panel);
  const error = agents.error ?? liveAgents.error ?? contextUsage.error;

  return (
    <>
      <main className="stage">
        {error && <p className="error">{error.message}</p>}
        {agents.data?.length === 0 && (
          <p className="empty">A sala está vazia. Adicione o primeiro guaxinim da equipe.</p>
        )}
        <OrgChart
          agents={agents.data ?? []}
          liveAgents={liveAgents.data ?? []}
          contextUsage={contextUsage.data ?? []}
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
            projectId={projectId}
            team={agents.data ?? []}
            onSaved={(agent) => setPanel(agent.id)}
          />
        </section>
      )}
      {selected && (
        <AgentPanel
          key={selected.id}
          agent={selected}
          team={agents.data ?? []}
          live={liveAgents.data?.find(({ id }) => id === selected.id)}
          onClose={() => setPanel(null)}
        />
      )}
    </>
  );
}
