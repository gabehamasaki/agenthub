import { Button } from "hamasakis-ui/button";
import { Notice } from "hamasakis-ui/notice";
import { Slider } from "hamasakis-ui/slider";
import { Switch } from "hamasakis-ui/switch";
import { Window } from "hamasakis-ui/window";
import type { ReactNode } from "react";
import { playSound, useSoundSettings } from "../../../lib/sounds";
import {
  useAppVersion,
  useAvailableUpdate,
  useInstallUpdate,
} from "../../updates/api/updates";

const WINDOW = "shrink-0";
const ROW = "flex items-center justify-between gap-4";

export function GeneralSettings({ themeControl }: { themeControl: ReactNode }) {
  const version = useAppVersion();
  const update = useAvailableUpdate();
  const install = useInstallUpdate();
  const [sound, setSound] = useSoundSettings();

  return (
    <div className="settings-general">
      <Window title="Aparência" className={WINDOW}>
        <div className={ROW}>
          <span>Tema claro ou escuro</span>
          {themeControl}
        </div>
      </Window>
      <Window title="Som" className={WINDOW}>
        <label className={ROW}>
          <span>Efeitos sonoros</span>
          <Switch
            checked={sound.enabled}
            aria-label="Efeitos sonoros"
            onCheckedChange={(enabled) => setSound({ ...sound, enabled })}
          />
        </label>
        <label className={ROW}>
          <span>Volume</span>
          <div
            className="w-48"
            onPointerUp={() => playSound("sent")}
            onKeyUp={() => playSound("sent")}
          >
            <Slider
              min={0}
              max={100}
              step={5}
              value={Math.round(sound.volume * 100)}
              disabled={!sound.enabled}
              aria-label="Volume dos efeitos sonoros"
              onValueChange={(volume) =>
                setSound({ ...sound, volume: volume / 100 })
              }
            />
          </div>
        </label>
      </Window>
      <Window title="Atualização" className={WINDOW}>
        <div className={ROW}>
          <span>Versão instalada</span>
          <strong>{version.data ?? "…"}</strong>
        </div>
        <div className={ROW}>
          {update.data ? (
            <>
              <span>A versão {update.data} está disponível.</span>
              <Button
                variant="primary"
                disabled={install.isPending}
                onClick={() => install.mutate()}
              >
                {install.isPending
                  ? `Instalando a ${update.data}…`
                  : "Atualizar agora"}
              </Button>
            </>
          ) : (
            <>
              <span>
                {update.isFetching
                  ? "Procurando uma versão nova…"
                  : "Você está na versão mais recente."}
              </span>
              <Button
                disabled={update.isFetching}
                onClick={() => update.refetch()}
              >
                Procurar agora
              </Button>
            </>
          )}
        </div>
        {install.error && (
          <Notice variant="error">{install.error.message}</Notice>
        )}
      </Window>
    </div>
  );
}
