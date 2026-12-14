import { useState } from "react";
import { AgentForm } from "../features/agents/components/agent-form";
import { PermissionRequest } from "../features/agents/components/permission-request";
import type { Agent, Provider } from "../features/agents/types/agent";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { Conversation } from "../features/conversation/components/conversation";

const INSTALL_HELP: Record<Provider, string> = {
  claude: "Rode no terminal: npm install -g @agentclientprotocol/claude-agent-acp@0.117.1",
  antigravity: "Instale a CLI do Antigravity e confira se o comando agy abre no terminal.",
};

interface AgentPanelProps {
  projectId: string;
  agent: Agent;
  team: Agent[];
  live?: LiveAgent;
  onClose: () => void;
}

export function AgentPanel({ projectId, agent, team, live, onClose }: AgentPanelProps) {
  const [tab, setTab] = useState<"conversation" | "profile">("conversation");

  return (
    <section className="window agent-panel" aria-label={agent.name}>
      <header className="window-title tabs">
        <button type="button" aria-pressed={tab === "conversation"} onClick={() => setTab("conversation")}>
          Conversa
        </button>
        <button type="button" aria-pressed={tab === "profile"} onClick={() => setTab("profile")}>
          Perfil
        </button>
        <button type="button" className="close" aria-label="Fechar painel" onClick={onClose}>
          ×
        </button>
      </header>
      {tab === "profile" ? (
        <AgentForm teamId={agent.teamId} team={team} agent={agent} />
      ) : (
        <Conversation
          projectId={projectId}
          agentId={agent.id}
          agentName={agent.name}
          installHelp={INSTALL_HELP[agent.provider]}
        >
          {live?.permissions.map((permission) => (
            <PermissionRequest
              key={permission.id}
              projectId={projectId}
              agentId={agent.id}
              agentName={agent.name}
              permission={permission}
            />
          ))}
        </Conversation>
      )}
    </section>
  );
}
