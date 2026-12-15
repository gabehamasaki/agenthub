import { useAcknowledgePluginDetection, useDetectedPlugins } from "../api/plugins";

interface PluginDetectionNoticeProps {
  projectId: string;
}

/** Tells the user, once, which plugins the app turned on because of what is in the project folder. */
export function PluginDetectionNotice({ projectId }: PluginDetectionNoticeProps) {
  const detected = useDetectedPlugins(projectId);
  const acknowledge = useAcknowledgePluginDetection(projectId);
  const plugin = detected.data?.[0];
  if (!plugin) return null;

  return (
    <aside className="work-alerts recovery-notice" aria-label="Plugin ativado">
      <section className="notice work-alert" role="status">
        <strong>Plugin {plugin.name} ativado</strong>
        <p>
          Encontrei um projeto {plugin.name} nesta pasta e liguei o plugin. Dá para desligar e configurar em
          "Skills e plugins".
        </p>
        <footer className="actions">
          <button
            type="button"
            className="button"
            disabled={acknowledge.isPending}
            onClick={() => acknowledge.mutate(plugin.id)}
          >
            Entendi
          </button>
        </footer>
      </section>
    </aside>
  );
}
