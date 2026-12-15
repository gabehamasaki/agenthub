import { useState } from "react";
import { PixelIcon } from "../components/pixel-icon";
import { useCeo } from "../features/agents/api/ceo";
import { AgentForm } from "../features/agents/components/agent-form";
import { PermissionRequest } from "../features/agents/components/permission-request";
import { ContextRing, contextShare } from "../features/agents/components/context-ring";
import { Face } from "../features/agents/components/face";
import { type Agent, PROVIDER_LABELS, type Provider } from "../features/agents/types/agent";
import type { ContextUsage } from "../features/agents/types/context-usage";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { useConnectedProviders } from "../features/plans/api/plans";
import { useAllowEverything } from "../features/projects/api/projects";
import { cliSkills, useCliExtensions } from "../features/cli-extensions/api/cli-extensions";
import { usePrompts } from "../features/prompts/api/prompts";
import { Conversation } from "../features/conversation/components/conversation";
import { DictationButton } from "../features/voice/components/dictation-button";
import { ListenButton } from "../features/voice/components/listen-button";

const INSTALL_HELP: Record<Provider, string> = {
  claude: "Rode no terminal: npm install -g @agentclientprotocol/claude-agent-acp@0.117.1",
  antigravity: "Instale a CLI do Antigravity e confira se o comando agy abre no terminal.",
};

interface AgentPanelProps {
  projectId: string;
  agent: Agent;
  team: Agent[];
  live?: LiveAgent;
  usage?: ContextUsage;
  onOpenDocument: (path: string) => void;
  onClose: () => void;
}

export function AgentPanel({
  projectId,
  agent,
  team,
  live,
  usage,
  onOpenDocument,
  onClose,
}: AgentPanelProps) {
  const [tab, setTab] = useState<"conversation" | "profile">("conversation");
  const [isWide, setIsWide] = useState(false);
  const prompts = usePrompts();
  const extensions = useCliExtensions(projectId);
  const ceo = useCeo();
  const allowEverything = useAllowEverything(projectId);
  const providers = useConnectedProviders();
  const isCeo = agent.teamId === null;
  const permission = live?.permissions[0];
  const nameOf = (agentId: string) =>
    [ceo.data, ...team].find((member) => member?.id === agentId)?.name ?? "alguém que saiu do time";
  const appSkills = (prompts.data ?? [])
    .filter(({ isSkill, onlyCeo }) => isSkill && (isCeo || !onlyCeo))
    .map(({ id, description }) => ({ name: id, description }));
  const skills = [...appSkills, ...cliSkills(extensions.data?.extensions ?? [], agent.provider, appSkills)];

  return (
    <section className="window agent-panel" data-wide={isWide} aria-label={agent.name}>
      <header className="window-title agent-header" data-provider={agent.provider}>
        <div className="portrait">
          <Face outfit={agent.outfit} />
        </div>
        <div className="identity">
          <h2>{agent.name}</h2>
          <p>{agent.roleTitle}</p>
          <small>{PROVIDER_LABELS[agent.provider]}</small>
        </div>
        <ContextRing usage={usage} />
        <small className="context-share">
          {Math.round(contextShare(usage) * 100)}% do contexto
        </small>
        <div className="panel-actions">
          <button
            type="button"
            aria-label={isWide ? "Estreitar painel" : "Alargar painel"}
            title={isWide ? "Estreitar painel" : "Alargar painel"}
            onClick={() => setIsWide(!isWide)}
          >
            <PixelIcon name={isWide ? "collapse" : "expand"} />
          </button>
          <button type="button" className="close" aria-label="Fechar painel" onClick={onClose}>
            ×
          </button>
        </div>
      </header>
      <div className="tabs">
        <button type="button" aria-pressed={tab === "conversation"} onClick={() => setTab("conversation")}>
          Conversa
        </button>
        <button type="button" aria-pressed={tab === "profile"} onClick={() => setTab("profile")}>
          Perfil
        </button>
      </div>
      {tab === "profile" ? (
        <div className="panel-form">
          <AgentForm teamId={agent.teamId} team={team} agent={agent} providers={providers} />
        </div>
      ) : (
        <Conversation
          projectId={projectId}
          agentId={agent.id}
          agentName={agent.name}
          installHelp={INSTALL_HELP[agent.provider]}
          avatar={<Face outfit={agent.outfit} />}
          onOpenDocument={onOpenDocument}
          skills={skills}
          nameOf={nameOf}
          Dictation={DictationButton}
          listen={(text) => <ListenButton agentId={agent.id} agentName={agent.name} text={text} />}
        >
          {live && permission && (
            <PermissionRequest
              key={permission.id}
              projectId={projectId}
              agentId={agent.id}
              agentName={agent.name}
              permission={permission}
              othersWaiting={live.permissions.length - 1}
            >
              <button
                type="button"
                className="button"
                title="Comandos e mudanças em arquivos passam a ser feitos sem perguntar. Desligue clicando no nome do projeto."
                disabled={allowEverything.isPending}
                onClick={() => allowEverything.mutate(true)}
              >
                Permitir tudo neste projeto
              </button>
              {allowEverything.error && (
                <p className="error" role="alert">
                  {allowEverything.error.message}
                </p>
              )}
            </PermissionRequest>
          )}
        </Conversation>
      )}
    </section>
  );
}
