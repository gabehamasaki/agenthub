import { useEffect, useRef, useState } from "react";
import { PixelIcon } from "../../../components/pixel-icon";
import { readAloud, useDownloadProgress, useInstallSpeech, useMissingSpeech } from "../api/voice";
import { speakableText } from "../utils/speakable-text";
import { DownloadOffer } from "./download-offer";

interface ListenButtonProps {
  agentId: string;
  agentName: string;
  /** Markdown, as the agent wrote it. */
  text: string;
}

/** Only one answer is read at a time. */
let stopPlaying: (() => void) | null = null;

export function ListenButton({ agentId, agentName, text }: ListenButtonProps) {
  const missing = useMissingSpeech(agentId);
  const install = useInstallSpeech(agentId);
  const progress = useDownloadProgress(install.isPending);
  const [isOffered, setIsOffered] = useState(false);
  const [state, setState] = useState<"idle" | "loading" | "playing">("idle");
  const [error, setError] = useState<string | null>(null);
  const stopMine = useRef<(() => void) | null>(null);

  useEffect(() => () => stopMine.current?.(), []);

  async function play() {
    setError(null);
    stopPlaying?.();
    setState("loading");
    // The webview's <audio> does not play WAV from memory; Web Audio decodes it in the app.
    const context = new AudioContext();
    try {
      const wav = await readAloud(agentId, speakableText(text));
      const source = context.createBufferSource();
      source.buffer = await context.decodeAudioData(wav);
      source.connect(context.destination);
      const stop = () => {
        source.onended = null;
        source.stop();
        void context.close();
        setState("idle");
        if (stopPlaying === stop) stopPlaying = null;
        stopMine.current = null;
      };
      stopPlaying = stop;
      stopMine.current = stop;
      source.onended = stop;
      source.start();
      setState("playing");
    } catch (cause) {
      void context.close();
      setState("idle");
      setError(cause instanceof Error ? cause.message : `Não consegui tocar o áudio: ${String(cause)}`);
    }
  }

  function listen() {
    if (missing.data) {
      setIsOffered(true);
      return;
    }
    void play();
  }

  const failure = error ?? (install.error ?? missing.error)?.message;

  return (
    <div className="listen">
      {state === "playing" ? (
        <button
          type="button"
          className="button quiet"
          aria-label="Parar de ouvir"
          title="Parar de ouvir"
          onClick={() => stopMine.current?.()}
        >
          <PixelIcon name="stop" />
        </button>
      ) : (
        <button
          type="button"
          className="button quiet"
          aria-label="Ouvir a resposta"
          title="Ouvir a resposta"
          disabled={state === "loading" || install.isPending || missing.isPending}
          onClick={listen}
        >
          {state === "loading" ? "Preparando a voz…" : <PixelIcon name="speaker" />}
        </button>
      )}
      {(isOffered || install.isPending) && missing.data && (
        <DownloadOffer
          what={`a voz de ${agentName}`}
          megabytes={missing.data}
          progress={progress}
          isDownloading={install.isPending}
          onAccept={() =>
            install.mutate(undefined, {
              onSuccess: () => {
                setIsOffered(false);
                void play();
              },
            })
          }
          onDecline={() => setIsOffered(false)}
        />
      )}
      {failure && (
        <p className="error" role="alert">
          {failure}
        </p>
      )}
    </div>
  );
}
