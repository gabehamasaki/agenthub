import { Checkbox } from "hamasakis-ui/checkbox";
import { Notice } from "hamasakis-ui/notice";
import { Window } from "hamasakis-ui/window";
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
    <Window title="Plugins do AgentHub" className="plugins">
      <p className="text-soft">Integrações opcionais. Desligadas, os agentes nem veem as ferramentas delas.</p>
      {plugins.isPending && <p className="text-soft">Carregando…</p>}
      {plugins.error && <Notice variant="error">{plugins.error.message}</Notice>}
      {setEnabled.error && <Notice variant="error">{setEnabled.error.message}</Notice>}
      <ul>
        {plugins.data?.map((plugin) => (
          <li key={plugin.id}>
            <label>
              <Checkbox
                checked={plugin.enabled}
                disabled={setEnabled.isPending}
                onCheckedChange={(checked) => setEnabled.mutate({ pluginId: plugin.id, enabled: checked === true })}
              />
              <strong>{plugin.name}</strong>
            </label>
            <p>{plugin.description}</p>
            {plugin.id === "godot" && plugin.enabled && <GodotSettings projectId={projectId} />}
          </li>
        ))}
      </ul>
    </Window>
  );
}
