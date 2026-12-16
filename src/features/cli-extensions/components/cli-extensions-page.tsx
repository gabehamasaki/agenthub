import { Notice } from "hamasakis-ui/notice";
import { PluginsSection } from "../../plugins/components/plugins-section";
import { ProviderIcon } from "../../../components/provider-icon";
import {
  type CliExtension,
  type ExtensionKind,
  type ExtensionOrigin,
  type ExtensionProvider,
  useCliExtensions,
} from "../api/cli-extensions";

const CLIS: { provider: ExtensionProvider; name: string }[] = [
  { provider: "claude", name: "Claude Code" },
  { provider: "antigravity", name: "Antigravity" },
];

const SECTIONS: { kind: ExtensionKind; title: string; empty: string }[] = [
  { kind: "skill", title: "Skills", empty: "Nenhuma skill instalada." },
  { kind: "plugin", title: "Plugins", empty: "Nenhum plugin ligado." },
  { kind: "mcpServer", title: "Servidores MCP", empty: "Nenhum servidor MCP configurado." },
];

function describeOrigin(origin: ExtensionOrigin): string {
  if (origin.type === "user") return "Seu";
  if (origin.type === "project") return "Do projeto";
  return `Plugin ${origin.name}`;
}

interface CliExtensionsPageProps {
  projectId: string;
}

/** What each CLI loads besides the app's tools, so the user sees what the agents can use. */
export function CliExtensionsPage({ projectId }: CliExtensionsPageProps) {
  const found = useCliExtensions(projectId);
  const extensions = found.data?.extensions ?? [];
  const unreadable = found.data?.unreadable ?? [];

  return (
    <main className="stage-scroll cli-extensions">
      <PluginsSection projectId={projectId} />
      <p className="hint cli-extensions-intro">
        Os guaxinins já usam tudo isto: cada CLI carrega sozinha o que você instalou nela. Para instalar ou
        remover, use a própria CLI. A lista se atualiza quando você volta para o app.
      </p>
      {found.error && <Notice variant="error">{found.error.message}</Notice>}
      {unreadable.length > 0 && (
        <Notice variant="error">
          <p>Não consegui ler estes arquivos, então o que está neles ficou de fora:</p>
          <ul>
            {unreadable.map(({ path, reason }) => (
              <li key={path}>
                <code>{path}</code>: {reason}
              </li>
            ))}
          </ul>
        </Notice>
      )}
      <div className="cli-extensions-columns">
        {CLIS.map(({ provider, name }) => (
          <section key={provider} className={`window cli-extensions-cli ${provider}`}>
            <h2 className="window-title">
              <ProviderIcon provider={provider} label={name} />
            </h2>
            {found.isPending && <p className="hint">Lendo o que está instalado…</p>}
            {found.isSuccess &&
              SECTIONS.map((section) => (
                <ExtensionList
                  key={section.kind}
                  title={section.title}
                  empty={section.empty}
                  extensions={extensions.filter((e) => e.provider === provider && e.kind === section.kind)}
                />
              ))}
          </section>
        ))}
      </div>
    </main>
  );
}

interface ExtensionListProps {
  title: string;
  empty: string;
  extensions: CliExtension[];
}

function ExtensionList({ title, empty, extensions }: ExtensionListProps) {
  return (
    <section className="cli-extensions-group">
      <h3>
        {title} <small>{extensions.length}</small>
      </h3>
      {extensions.length === 0 && <p className="hint">{empty}</p>}
      <ul>
        {extensions.map((extension) => (
          <li key={`${extension.name}-${describeOrigin(extension.origin)}`}>
            <div className="cli-extension-heading">
              <strong>{extension.name}</strong>
              <span className="cli-extension-origin">{describeOrigin(extension.origin)}</span>
            </div>
            {extension.description && <p>{extension.description}</p>}
          </li>
        ))}
      </ul>
    </section>
  );
}
