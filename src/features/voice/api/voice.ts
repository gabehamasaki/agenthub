import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { callCommand } from "../../../lib/tauri";

export interface DownloadProgress {
  received: number;
  total: number;
}

const dictationKey = ["missing-dictation"];
const speechKey = (agentId: string) => ["missing-speech", agentId];

/** Megabytes to download before dictating, or `null` when it is ready. */
export function useMissingDictation() {
  return useQuery({
    queryKey: dictationKey,
    queryFn: () => callCommand<number | null>("missing_dictation"),
  });
}

export function useInstallDictation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<null>("install_dictation"),
    onSettled: () => queryClient.invalidateQueries({ queryKey: dictationKey }),
  });
}

/** Megabytes to download before hearing the agent, or `null` when its voice is ready. */
export function useMissingSpeech(agentId: string) {
  return useQuery({
    queryKey: speechKey(agentId),
    queryFn: () => callCommand<number | null>("missing_speech", { agentId }),
  });
}

export function useInstallSpeech(agentId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<null>("install_speech", { agentId }),
    // Another agent may share the engine or the speaker.
    onSettled: () => queryClient.invalidateQueries({ queryKey: ["missing-speech"] }),
  });
}

/** `audio` is mono, at 16 kHz. */
export function useTranscribe() {
  return useMutation({
    mutationFn: (audio: Float32Array) =>
      callCommand<string>("transcribe", new Float32Array(audio).buffer),
  });
}

/** Returns a WAV file in the agent's voice. */
export function readAloud(agentId: string, text: string) {
  return callCommand<ArrayBuffer>("read_aloud", { agentId, text });
}

/** While `active`, how much of the current voice download has arrived. */
export function useDownloadProgress(active: boolean) {
  const [progress, setProgress] = useState<DownloadProgress | null>(null);

  useEffect(() => {
    if (!active) return;
    const listening = listen<DownloadProgress>("voice-download", ({ payload }) => setProgress(payload));
    return () => {
      setProgress(null);
      void listening.then((stopListening) => stopListening());
    };
  }, [active]);

  return progress;
}
