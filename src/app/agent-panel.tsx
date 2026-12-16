import { useEffect, useState } from "react";
import { PixelIcon } from "../components/pixel-icon";
import { ProviderIcon } from "../components/provider-icon";
import { useClearChat, useRenewChat } from "../features/conversation/api/conversation";
import { useCeo } from "../features/agents/api/ceo";
import { AgentForm } from "../features/agents/components/agent-form";
import { PermissionRequest } from "../features/agents/components/permission-request";
import { ContextRing, contextShare } from "../features/agents/components/context-ring";
import { Face } from "../features/agents/components/face";
import { type Agent, PROVIDER_LABELS, type Provider } from "../features/agents/types/agent";
import { useSessionCost } from "../features/agents/api/session-cost";
import type { ContextUsage } from "../features/agents/types/context-usage";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { useConnectedProviders } from "../features/plans/api/plans";
import { useSetPermissions } from "../features/projects/api/projects";
import { useProjectSkills } from "../features/project-knowledge/api/project-knowledge";
import { cliSkills, useCliExtensions } from "../features/cli-extensions/api/cli-extensions";
import { usePrompts } from "../features/prompts/api/prompts";
import { useDailySpends } from "../features/usage/api/daily-spends";
import { formatCost, formatTokens, localDay, total } from "../features/usage/utils/summarize";
import { History } from "../features/conversation/components/history";
import { Conversation } from "../features/conversation/components/conversation";
import { DictationButton } from "../features/voice/components/dictation-button";
import { ListenButton } from "../features/voice/components/listen-button";

/** Whether the chat takes the whole workspace, which the user keeps from one agent to the next. */
const FULL_KEY = "agenthub-chat-full";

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
  const [tab, setTab] = useState<"conversation" | "history" | "profile">("conversation");
  const [isWide, setIsWide] = useState(false);
  const [isFull, setIsFull] = useState(() => localStorage.getItem(FULL_KEY) === "true");
  const [confirmsClear, setConfirmsClear] = useState(false);
  const clearChat = useClearChat(projectId, agent.id);
  const renewChat = useRenewChat(projectId, agent.id);
  const prompts = usePrompts();
  const extensions = useCliExtensions(projectId);
  const sessionCost = useSessionCost().data?.find((cost) => cost.agentId === agent.id && cost.projectId === projectId);
  const spends = useDailySpends(1, live ? 3000 : undefined);
  const today = total(
    (spends.data ?? []).filter(
      (spend) => spend.agentId === agent.id && spend.projectId === projectId && spend.day === localDay(0),
    ),
  );

  function changeFull(full: boolean) {
    localStorage.setItem(FULL_KEY, String(full));
    setIsFull(full);
  }

  useEffect(() => {
    if (!isFull) return;
    // A key that already closed the list of skills or files has done its part.
    const leave = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      localStorage.setItem(FULL_KEY, "false");
      setIsFull(false);
    };
    window.addEventListener("keydown", leave);
    return () => window.removeEventListener("keydown", leave);
  }, [isFull]);
  const ceo = useCeo();
  const setPermissions = useSetPermissions(projectId);
  const providers = useConnectedProviders();
  const isCeo = agent.teamId === null;
  const permission = live?.permissions[0];
  const nameOf = (agentId: string) =>
    [ceo.data, ...team].find((member) => member?.id === agentId)?.name ?? "alguém que saiu do time";
  const appSkills = (prompts.data ?? [])
    .filter(({ isSkill, onlyCeo }) => isSkill && (isCeo || !onlyCeo))
    .map(({ id, description }) => ({ name: id, description }));
  const projectSkills = (useProjectSkills(projectId).data ?? []).map(({ name, description }) => ({ name, description }));
  const skills = [...appSkills, ...projectSkills, ...cliSkills(extensions.data?.extensions ?? [], agent.provider, appSkills)];

  return (
    <section className="window agent-panel" data-wide={isWide} data-full={isFull} aria-label={agent.name}>
      <header className="window-title agent-header" data-provider={agent.provider}>
        <div className="portrait">
          <Face outfit={agent.outfit} />
        </div>
        <div className="identity">
          <h2>{agent.name}</h2>
          <p>{agent.roleTitle}</p>
          <small>
            <ProviderIcon provider={agent.provider} label={PROVIDER_LABELS[agent.provider]} />
          </small>
        </div>
        <ContextRing usage={usage} />
        <div className="context-meter">
          <small className="context-share">{Math.round(contextShare(usage) * 100)}% do contexto</small>
          {today.tokens > 0 && (
            <small
              className="token-spend"
              title="Tokens gastos hoje neste projeto; o valor em dólar é estimado pelos preços da API"
            >
              {formatTokens(today.tokens)} tokens hoje
              {today.unpricedTokens < today.tokens && (
                <>
                  <br />
                  {formatCost(today.costMicros)} estimado
                </>
              )}
            </small>
          )}
          {sessionCost && (
            <small className="token-spend" title="Custo deste chat até agora, informado pela CLI; estimado, não é cobrança">
              Chat: {formatCost(sessionCost.costMicros)} estimado
            </small>
          )}
        </div>
        <div className="panel-actions">
          {confirmsClear ? (
            <button
              type="button"
              className="button"
              data-clear
              onClick={() => clearChat.mutate(undefined, { onSettled: () => setConfirmsClear(false) })}
              onBlur={() => setConfirmsClear(false)}
              autoFocus
            >
              Apagar a conversa?
            </button>
          ) : (
            <button
              type="button"
              data-resize
              aria-label="Limpar chat"
              title={live ? "Espere o agente terminar para limpar o chat" : "Limpar chat e contexto"}
              disabled={live !== undefined && live.activity.type !== "resting"}
              onClick={() => setConfirmsClear(true)}
            >
              <PixelIcon name="trash" />
            </button>
          )}
          <button
            type="button"
            data-resize
            aria-label="Renovar contexto"
            title={
              live && live.activity.type !== "resting"
                ? "Espere o agente terminar para renovar o contexto"
                : "Renovar contexto: o agente deixa uma nota e o próximo chat começa leve"
            }
            disabled={renewChat.isPending || (live !== undefined && live.activity.type !== "resting")}
            onClick={() => renewChat.mutate()}
          >
            <PixelIcon name="retry" />
          </button>
          {!isFull && (
            <button
              type="button"
              data-resize
              aria-label={isWide ? "Estreitar painel" : "Alargar painel"}
              title={isWide ? "Estreitar painel" : "Alargar painel"}
              onClick={() => setIsWide(!isWide)}
            >
              <PixelIcon name={isWide ? "collapse" : "expand"} />
            </button>
          )}
          <button
            type="button"
            data-resize
            aria-label={isFull ? "Sair da tela cheia" : "Tela cheia"}
            title={isFull ? "Sair da tela cheia (Esc)" : "Tela cheia"}
            onClick={() => changeFull(!isFull)}
          >
            <PixelIcon name={isFull ? "windowed" : "fullscreen"} />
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
        <button type="button" aria-pressed={tab === "history"} onClick={() => setTab("history")}>
          Histórico
        </button>
        <button type="button" aria-pressed={tab === "profile"} onClick={() => setTab("profile")}>
          Perfil
        </button>
      </div>
      {tab === "profile" ? (
        <div className="panel-form">
          <AgentForm teamId={agent.teamId} team={team} agent={agent} providers={providers} />
        </div>
      ) : tab === "history" ? (
        <History
          projectId={projectId}
          agentId={agent.id}
          installHelp={INSTALL_HELP[agent.provider]}
          avatar={<Face outfit={agent.outfit} />}
          onOpenDocument={onOpenDocument}
          nameOf={nameOf}
        />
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
                title="Comandos e mudanças em arquivos, dentro ou fora da pasta, passam a ser feitos sem perguntar. Mude clicando no nome do projeto."
                disabled={setPermissions.isPending}
                onClick={() => setPermissions.mutate("everything")}
              >
                Permitir tudo neste projeto
              </button>
              {setPermissions.error && (
                <p className="error" role="alert">
                  {setPermissions.error.message}
                </p>
              )}
            </PermissionRequest>
          )}
        </Conversation>
      )}
    </section>
  );
}
