import { useState } from "react";
import { useAgents } from "../features/agents/api/agents";
import { AgentForm } from "../features/agents/components/agent-form";
import { OrgChart } from "../features/agents/components/org-chart";

export function TeamView({ projectId }: { projectId: string }) {
  const agents = useAgents(projectId);
  const [openForm, setOpenForm] = useState<{ agentId?: string } | null>(null);

  if (agents.error) return <main className="stage"><p className="error">{agents.error.message}</p></main>;
  if (!agents.data) return <main className="stage" />;

  return (
    <>
      <main className="stage">
        {agents.data.length === 0 && (
          <p className="empty">A sala está vazia. Adicione o primeiro guaxinim da equipe.</p>
        )}
        <OrgChart
          agents={agents.data}
          selectedId={openForm?.agentId ?? null}
          onSelect={(agentId) => setOpenForm({ agentId })}
        />
        <button type="button" className="button primary" onClick={() => setOpenForm({})}>
          Adicionar guaxinim
        </button>
      </main>
      {openForm && (
        <AgentForm
          key={openForm.agentId ?? "new"}
          projectId={projectId}
          team={agents.data}
          agent={agents.data.find((agent) => agent.id === openForm.agentId)}
          onSaved={() => {
            if (!openForm.agentId) setOpenForm(null);
          }}
          onClose={() => setOpenForm(null)}
        />
      )}
    </>
  );
}
