import { GodotSettings } from "./godot-settings";
import { usePlugins, useSetPluginEnabled } from "../api/plugins";

interface PluginsSectionProps {
  projectId: string;
}

/** The integrations of AgentHub itself, which the user turns on for this project. */
export function PluginsSection({ projectId }: PluginsSectionProps) {
  const plugins = usePlugins(projectId);
  const setEnabled = useSetPluginEnabled(projectId);

  return (
    <section className="window plugins">
      <h2 className="window-title">Plugins do AgentHub</h2>
      <p className="hint">Integrações opcionais. Desligadas, os agentes nem veem as ferramentas delas.</p>
      {plugins.isPending && <p className="hint">Carregando…</p>}
      {plugins.error && <p className="error">{plugins.error.message}</p>}
      {setEnabled.error && <p className="error">{setEnabled.error.message}</p>}
      <ul>
        {plugins.data?.map((plugin) => (
          <li key={plugin.id}>
            <label>
              <input
                type="checkbox"
                checked={plugin.enabled}
                disabled={setEnabled.isPending}
                onChange={(event) =>
                  setEnabled.mutate({ pluginId: plugin.id, enabled: event.target.checked })
                }
              />
              <strong>{plugin.name}</strong>
            </label>
            <p>{plugin.description}</p>
            {plugin.id === "godot" && plugin.enabled && <GodotSettings projectId={projectId} />}
          </li>
        ))}
      </ul>
    </section>
  );
}
