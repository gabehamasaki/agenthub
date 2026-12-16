import type { ReactNode } from "react";
import { type PromptDrafts, PromptEditor } from "../../prompts/components/prompt-editor";
import { UsageDashboard } from "../../usage/components/usage-dashboard";
import { useAppVersion } from "../../updates/api/updates";
import { GeneralSettings } from "./general-settings";
import { WhatsNew } from "./whats-new";

export type SettingsTab = "general" | "whatsNew" | "prompts" | "usage";

const TABS: { id: SettingsTab; label: string }[] = [
  { id: "general", label: "Geral" },
  { id: "whatsNew", label: "Novidades" },
  { id: "prompts", label: "Prompts" },
  { id: "usage", label: "Uso" },
];

interface SettingsPageProps {
  tab: SettingsTab;
  onTabChange: (tab: SettingsTab) => void;
  /** The theme, palette and accessibility controls live in the app, which features cannot import. */
  appearance: ReactNode;
  promptDrafts: PromptDrafts;
  onPromptDraftsChange: (drafts: PromptDrafts) => void;
}

export function SettingsPage({ tab, onTabChange, appearance, promptDrafts, onPromptDraftsChange }: SettingsPageProps) {
  const version = useAppVersion();

  return (
    <div className="settings">
      <nav className="pages settings-tabs" aria-label="Configurações">
        {TABS.map(({ id, label }) => (
          <button key={id} type="button" aria-current={id === tab ? "page" : undefined} onClick={() => onTabChange(id)}>
            {label}
          </button>
        ))}
      </nav>
      {tab === "general" && <GeneralSettings appearance={appearance} />}
      {tab === "whatsNew" && <WhatsNew currentVersion={version.data} />}
      {tab === "prompts" && <PromptEditor drafts={promptDrafts} onDraftsChange={onPromptDraftsChange} />}
      {tab === "usage" && <UsageDashboard />}
    </div>
  );
}
