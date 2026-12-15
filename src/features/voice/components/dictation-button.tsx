import { useEffect, useRef, useState } from "react";
import { PixelIcon } from "../../../components/pixel-icon";
import { useDownloadProgress, useInstallDictation, useMissingDictation, useTranscribe } from "../api/voice";
import { describeMicrophoneError, type Recording, startRecording } from "../utils/recorder";
import { DownloadOffer } from "./download-offer";

interface DictationButtonProps {
  /** Receives what the user said, to put in the message for review. */
  onText: (text: string) => void;
}

export function DictationButton({ onText }: DictationButtonProps) {
  const missing = useMissingDictation();
  const install = useInstallDictation();
  const progress = useDownloadProgress(install.isPending);
  const transcribe = useTranscribe();
  const [isOffered, setIsOffered] = useState(false);
  const [recording, setRecording] = useState<Recording | null>(null);
  const [seconds, setSeconds] = useState(0);
  const [microphoneError, setMicrophoneError] = useState<string | null>(null);
  const latest = useRef<Recording | null>(null);

  useEffect(() => {
    latest.current = recording;
  }, [recording]);

  useEffect(() => () => latest.current?.cancel(), []);

  useEffect(() => {
    if (!recording) return;
    const startedAt = Date.now();
    const timer = setInterval(() => setSeconds(Math.floor((Date.now() - startedAt) / 1000)), 250);
    return () => clearInterval(timer);
  }, [recording]);

  async function record() {
    setMicrophoneError(null);
    transcribe.reset();
    try {
      setSeconds(0);
      setRecording(await startRecording());
    } catch (error) {
      setMicrophoneError(describeMicrophoneError(error));
    }
  }

  async function stop() {
    if (!recording) return;
    setRecording(null);
    const audio = await recording.stop();
    transcribe.mutate(audio, { onSuccess: onText });
  }

  function start() {
    if (missing.data) {
      setIsOffered(true);
      return;
    }
    void record();
  }

  const error = microphoneError ?? (transcribe.error ?? install.error ?? missing.error)?.message;
  const minutes = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;

  return (
    <>
      {(isOffered || install.isPending) && missing.data && (
        <DownloadOffer
          what="o Whisper, que entende a sua fala"
          megabytes={missing.data}
          progress={progress}
          isDownloading={install.isPending}
          onAccept={() => install.mutate(undefined, { onSuccess: () => setIsOffered(false) })}
          onDecline={() => setIsOffered(false)}
        />
      )}
      {error && (
        <p className="voice-note error" role="alert">
          {error}
        </p>
      )}
      {recording ? (
        <button
          type="button"
          className="button dictate"
          aria-pressed="true"
          aria-label={`Parar de ditar, ${minutes}`}
          title="Parar de ditar"
          onClick={() => void stop()}
        >
          <PixelIcon name="stop" /> {minutes}
        </button>
      ) : (
        <button
          type="button"
          className="button dictate"
          aria-pressed="false"
          aria-label="Ditar"
          disabled={transcribe.isPending || install.isPending || missing.isPending}
          title="Ditar: fale e clique de novo para parar. O texto aparece aqui para você revisar."
          onClick={start}
        >
          {transcribe.isPending ? "Entendendo…" : <PixelIcon name="microphone" />}
        </button>
      )}
    </>
  );
}
