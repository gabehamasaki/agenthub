import type { ReactNode } from "react";
import { playSound, useSoundSettings } from "../../../lib/sounds";
import { useAppVersion, useAvailableUpdate, useInstallUpdate } from "../../updates/api/updates";

export function GeneralSettings({ themeControl }: { themeControl: ReactNode }) {
  const version = useAppVersion();
  const update = useAvailableUpdate();
  const install = useInstallUpdate();
  const [sound, setSound] = useSoundSettings();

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
        <h2 className="window-title">Som</h2>
        <label className="setting-row">
          <span>Efeitos sonoros</span>
          <input
            type="checkbox"
            checked={sound.enabled}
            onChange={({ target }) => setSound({ ...sound, enabled: target.checked })}
          />
        </label>
        <label className="setting-row">
          <span>Volume</span>
          <input
            type="range"
            min={0}
            max={100}
            step={5}
            value={Math.round(sound.volume * 100)}
            disabled={!sound.enabled}
            aria-label="Volume dos efeitos sonoros"
            onChange={({ target }) => setSound({ ...sound, volume: Number(target.value) / 100 })}
            onPointerUp={() => playSound("sent")}
            onKeyUp={() => playSound("sent")}
          />
        </label>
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
