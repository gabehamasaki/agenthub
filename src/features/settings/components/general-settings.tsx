import type { ReactNode } from "react";
import { useAppVersion, useAvailableUpdate, useInstallUpdate } from "../../updates/api/updates";

export function GeneralSettings({ themeControl }: { themeControl: ReactNode }) {
  const version = useAppVersion();
  const update = useAvailableUpdate();
  const install = useInstallUpdate();

  return (
    <div className="settings-general">
      <section className="window">
        <h2 className="window-title">Aparência</h2>
        <div className="setting-row">
          <span>Tema claro ou escuro</span>
          {themeControl}
        </div>
      </section>
      <section className="window">
        <h2 className="window-title">Atualização</h2>
        <div className="setting-row">
          <span>Versão instalada</span>
          <strong>{version.data ?? "…"}</strong>
        </div>
        <div className="setting-row">
          {update.data ? (
            <>
              <span>A versão {update.data} está disponível.</span>
              <button
                type="button"
                className="button primary"
                disabled={install.isPending}
                onClick={() => install.mutate()}
              >
                {install.isPending ? `Instalando a ${update.data}…` : "Atualizar agora"}
              </button>
            </>
          ) : (
            <>
              <span>{update.isFetching ? "Procurando uma versão nova…" : "Você está na versão mais recente."}</span>
              <button type="button" className="button" disabled={update.isFetching} onClick={() => update.refetch()}>
                Procurar agora
              </button>
            </>
          )}
        </div>
        {install.error && (
          <p className="error" role="alert">
            {install.error.message}
          </p>
        )}
      </section>
    </div>
  );
}
