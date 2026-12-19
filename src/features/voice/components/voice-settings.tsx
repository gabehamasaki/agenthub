import { Notice } from "hamasakis-ui/notice";
import { Select } from "hamasakis-ui/select";
import { Switch } from "hamasakis-ui/switch";
import { ToggleGroup } from "hamasakis-ui/toggle";
import { Window } from "hamasakis-ui/window";
import { useSaveVoiceSettings, useVoiceSettings, type VoiceSettings } from "../api/voice";

const ROW = "flex items-center justify-between gap-4";
const AUTOMATIC = "auto";

const LANGUAGES = [
  { value: AUTOMATIC, label: "Automático" },
  { value: "pt", label: "Português" },
  { value: "en", label: "Inglês" },
  { value: "es", label: "Espanhol" },
];

const SPEEDS = [75, 100, 125, 150, 200].map((percent) => ({
  value: String(percent),
  label: `${percent / 100}×`.replace(".", ","),
}));

const SEND_PAUSES = [500, 1000, 1500, 2000, 3000, 5000].map((milliseconds) => ({
  value: String(milliseconds),
  label: `${milliseconds / 1000} s`.replace(".", ","),
}));

const PUSH_TO_TALK = ["Ctrl+Alt", "Ctrl+Shift", "Alt+Shift"].map((keys) => ({
  value: keys,
  label: keys.replace("+", " + "),
}));

export function VoiceSettingsPanel() {
  const settings = useVoiceSettings();
  const save = useSaveVoiceSettings();

  if (settings.error) return <Notice variant="error">{settings.error.message}</Notice>;
  if (!settings.data) return null;
  const current = settings.data;

  function change(changes: Partial<VoiceSettings>) {
    save.mutate({ ...current, ...changes });
  }

  return (
    <div className="settings-general">
      {save.error && <Notice variant="error">{save.error.message}</Notice>}
      <Window title="Ditado" className="shrink-0">
        <div className={ROW}>
          <span>Idioma falado</span>
          <div className="w-48">
            <Select
              options={LANGUAGES}
              value={current.language ?? AUTOMATIC}
              aria-label="Idioma falado"
              onValueChange={(value) => change({ language: value === AUTOMATIC ? null : value })}
            />
          </div>
        </div>
      </Window>
      <Window title="Respostas faladas" className="shrink-0">
        <label className={ROW}>
          <span>Ler respostas em voz alta</span>
          <Switch
            checked={current.readAloud}
            aria-label="Ler respostas em voz alta"
            onCheckedChange={(readAloud) => change({ readAloud })}
          />
        </label>
        <div className={ROW}>
          <span>Velocidade</span>
          <ToggleGroup
            options={SPEEDS}
            value={String(current.speedPercent)}
            onValueChange={(value) => change({ speedPercent: Number(value) })}
          />
        </div>
      </Window>
      <Window title="Conversa por voz" className="shrink-0">
        <div className={ROW}>
          <span>Pausa antes de enviar</span>
          <ToggleGroup
            options={SEND_PAUSES}
            value={String(current.sendPauseMs)}
            onValueChange={(value) => change({ sendPauseMs: Number(value) })}
          />
        </div>
        <div className={ROW}>
          <span>Tecla de apertar para falar</span>
          <div className="w-48">
            <Select
              options={PUSH_TO_TALK}
              value={current.pushToTalk}
              aria-label="Tecla de apertar para falar"
              onValueChange={(pushToTalk) => change({ pushToTalk })}
            />
          </div>
        </div>
      </Window>
    </div>
  );
}
