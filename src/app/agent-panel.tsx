import { useState } from "react";
import { AgentForm } from "../features/agents/components/agent-form";
import { PermissionRequest } from "../features/agents/components/permission-request";
import type { Agent, Provider } from "../features/agents/types/agent";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { Conversation } from "../features/conversation/components/conversation";

const CLI_SETUP: Record<Provider, { install: string; login: string }> = {
  claude: {
    install: "Rode no terminal: npm install -g @agentclientprotocol/claude-agent-acp@0.117.1",
    login: "claude",
  },
  antigravity: {
    install: "Instale a CLI do Antigravity e confira se o comando agy abre no terminal.",
    login: "agy",
  },
};

interface AgentPanelProps {
  agent: Agent;
  team: Agent[];
  live?: LiveAgent;
  onClose: () => void;
}

export function AgentPanel({ agent, team, live, onClose }: AgentPanelProps) {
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
        <AgentForm projectId={agent.projectId} team={team} agent={agent} />
      ) : (
        <Conversation agentId={agent.id} agentName={agent.name} setup={CLI_SETUP[agent.provider]}>
          {live?.permissions.map((permission) => (
            <PermissionRequest
              key={permission.id}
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
