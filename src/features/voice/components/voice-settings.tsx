import { Button } from "hamasakis-ui/button";
import { Field, Input } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Select } from "hamasakis-ui/select";
import { Switch } from "hamasakis-ui/switch";
import { ToggleGroup } from "hamasakis-ui/toggle";
import { Window } from "hamasakis-ui/window";
import { useState } from "react";
import {
  useDownloadProgress,
  useElevenLabsVoices,
  useInstallDictation,
  useRecheckElevenLabsKey,
  useSaveElevenLabsKey,
  useMissingDictation,
  useSaveVoiceSettings,
  useVoiceSettings,
  type DictationModel,
  type DictationProvider,
  type ElevenLabsModel,
  type SpeechProvider,
  type VoiceSettings,
} from "../api/voice";
import { DownloadOffer } from "./download-offer";

const ROW = "flex items-center justify-between gap-4";
const AUTOMATIC = "auto";

const DICTATION_PROVIDERS: { value: DictationProvider; label: string }[] = [
  { value: "local", label: "Este computador (Whisper)" },
  { value: "elevenLabs", label: "ElevenLabs Scribe v2 (nuvem)" },
];

const SPEECH_PROVIDERS: { value: SpeechProvider; label: string }[] = [
  { value: "local", label: "Este computador (Piper)" },
  { value: "elevenLabs", label: "ElevenLabs (nuvem)" },
];

const ELEVENLABS_MODELS: { value: ElevenLabsModel; label: string; appliesSpeed: boolean }[] = [
  { value: "v4", label: "Eleven v4 (mais preciso)", appliesSpeed: false },
  { value: "v3", label: "Eleven v3 (expressivo)", appliesSpeed: false },
  { value: "multilingualV2", label: "Multilingual v2 (mais natural)", appliesSpeed: true },
  { value: "flashV2_5", label: "Flash v2.5 (mais rápido)", appliesSpeed: true },
];

const DICTATION_MODELS: { value: DictationModel; label: string; what: string }[] = [
  { value: "small", label: "Whisper small (rápido)", what: "o modelo Whisper small" },
  { value: "largeV3Turbo", label: "Whisper large-v3 turbo (mais preciso)", what: "o modelo Whisper large-v3 turbo" },
];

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
  const missing = useMissingDictation();
  const install = useInstallDictation();
  const progress = useDownloadProgress(install.isPending);
  const saveKey = useSaveElevenLabsKey();
  const recheckKey = useRecheckElevenLabsKey();
  const [apiKey, setApiKey] = useState("");
  const voices = useElevenLabsVoices(settings.data?.speechProvider === "elevenLabs" && Boolean(settings.data.elevenlabsKeySaved));

  if (settings.error) return <Notice variant="error">{settings.error.message}</Notice>;
  if (!settings.data) return null;
  const current = settings.data;
  const speedApplies =
    current.speechProvider === "local" ||
    (ELEVENLABS_MODELS.find(({ value }) => value === current.elevenlabsModel)?.appliesSpeed ?? true);
  const voiceOptions = [
    ...(voices.data ?? []).map(({ id, name }) => ({ value: id, label: name })),
    ...(voices.data?.some(({ id }) => id === current.elevenlabsVoiceId)
      ? []
      : [{ value: current.elevenlabsVoiceId, label: "Voz atual" }]),
  ];

  const usesElevenLabs = current.dictationProvider === "elevenLabs" || current.speechProvider === "elevenLabs";

  function change(changes: Partial<VoiceSettings>) {
    save.mutate({ ...current, ...changes });
  }

  return (
    <div className="settings-general">
      {save.error && <Notice variant="error">{save.error.message}</Notice>}
      {usesElevenLabs && (
        <Window title="ElevenLabs" className="shrink-0">
          <Field
            label="Chave de API da ElevenLabs"
            hint="O áudio e o texto vão para a ElevenLabs e a cobrança é na sua conta. A chave fica guardada neste computador. Crie uma chave restrita, só com Text to Speech, Speech to Text e Voices (leitura)."
          >
            {saveKey.error && <Notice variant="error">{saveKey.error.message}</Notice>}
            {recheckKey.error && <Notice variant="error">{recheckKey.error.message}</Notice>}
            {current.elevenlabsKeyExtraPermissions.length > 0 && (
              <Notice variant="error">
                Atenção: esta chave tem mais permissões do que o AgentHub precisa (
                {current.elevenlabsKeyExtraPermissions.join(", ")}). Se ela vazar, dá acesso a mais do que a voz.
                Crie uma chave restrita no site da ElevenLabs, ou tire essas permissões e verifique de novo.
              </Notice>
            )}
            {current.elevenlabsKeySaved ? (
              <span className="flex gap-2">
                <Button type="button" size="sm" disabled={recheckKey.isPending} onClick={() => recheckKey.mutate()}>
                  Verificar permissões
                </Button>
                <Button type="button" size="sm" onClick={() => saveKey.mutate(null)}>
                  Remover chave
                </Button>
              </span>
            ) : (
              <span className="flex gap-2">
                <Input
                  type="password"
                  value={apiKey}
                  onChange={(event) => setApiKey(event.target.value)}
                  autoComplete="off"
                />
                <Button
                  type="button"
                  size="sm"
                  variant="primary"
                  disabled={apiKey.trim() === "" || saveKey.isPending}
                  onClick={() => saveKey.mutate(apiKey, { onSuccess: () => setApiKey("") })}
                >
                  Salvar
                </Button>
              </span>
            )}
          </Field>
        </Window>
      )}
      <Window title="Ditado" className="shrink-0">
        <div className={ROW}>
          <span>Reconhecimento de voz</span>
          <div className="w-72">
            <Select
              options={DICTATION_PROVIDERS}
              value={current.dictationProvider}
              aria-label="Provedor de reconhecimento de voz"
              onValueChange={(dictationProvider) => change({ dictationProvider: dictationProvider as DictationProvider })}
            />
          </div>
        </div>
        {current.dictationProvider === "local" && (
        <div className={ROW}>
          <span>Modelo local</span>
          <div className="w-72">
            <Select
              options={DICTATION_MODELS}
              value={current.dictationModel}
              aria-label="Modelo de reconhecimento de voz"
              onValueChange={(dictationModel) => change({ dictationModel: dictationModel as DictationModel })}
            />
          </div>
        </div>
        )}
        {current.dictationProvider === "local" && missing.data != null && (
          <>
            {install.error && <Notice variant="error">{install.error.message}</Notice>}
            <DownloadOffer
              what={DICTATION_MODELS.find(({ value }) => value === current.dictationModel)?.what ?? "o modelo"}
              megabytes={missing.data}
              progress={progress}
              isDownloading={install.isPending}
              onAccept={() => install.mutate()}
              onDecline={() => change({ dictationModel: "small" })}
            />
          </>
        )}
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
          <span>Voz das respostas</span>
          <div className="w-72">
            <Select
              options={SPEECH_PROVIDERS}
              value={current.speechProvider}
              aria-label="Provedor da voz das respostas"
              onValueChange={(speechProvider) => change({ speechProvider: speechProvider as SpeechProvider })}
            />
          </div>
        </div>
        {current.speechProvider === "elevenLabs" && (
          <>
            <div className={ROW}>
              <span>Modelo</span>
              <div className="w-72">
                <Select
                  options={ELEVENLABS_MODELS}
                  value={current.elevenlabsModel}
                  aria-label="Modelo de voz da ElevenLabs"
                  onValueChange={(elevenlabsModel) => change({ elevenlabsModel: elevenlabsModel as ElevenLabsModel })}
                />
              </div>
            </div>
            <div className={ROW}>
              <span>Voz</span>
              <div className="w-72">
                <Select
                  options={voiceOptions}
                  value={current.elevenlabsVoiceId}
                  aria-label="Voz da ElevenLabs"
                  onValueChange={(elevenlabsVoiceId) => change({ elevenlabsVoiceId })}
                />
              </div>
            </div>
            {voices.error && <Notice variant="error">{voices.error.message}</Notice>}
            {!current.elevenlabsKeySaved && <p className="voice-note">Salve a chave de API para escolher a voz.</p>}
            <p className="voice-note">Todos os agentes falam com a mesma voz da ElevenLabs.</p>
          </>
        )}
        <div className={ROW}>
          <span>Velocidade</span>
          <ToggleGroup
            options={SPEEDS}
            value={String(current.speedPercent)}
            onValueChange={(value) => change({ speedPercent: Number(value) })}
          />
        </div>
        {!speedApplies && (
          <p className="voice-note">O modelo escolhido da ElevenLabs não muda a velocidade. Use Multilingual v2 ou Flash v2.5.</p>
        )}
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
