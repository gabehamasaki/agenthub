import { useMutation, useMutationState, useQuery, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { callCommand } from "../../../lib/tauri";

export interface DownloadProgress {
  received: number;
  total: number;
}

const dictationKey = ["missing-dictation"];
const installVoicesKey = ["install-voices"];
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

export interface MissingVoices {
  /** Megabytes, or `null` when it is ready. */
  dictation: number | null;
  speech: number | null;
}

export function useMissingVoices() {
  return useQuery({
    queryKey: ["missing-voices"],
    queryFn: () => callCommand<MissingVoices>("missing_voices"),
  });
}

/** Keeps going after the screen that started it closes. */
export function useInstallVoices() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationKey: installVoicesKey,
    mutationFn: (choice: { dictation: boolean; speech: boolean }) => callCommand<null>("install_voices", choice),
    onSettled: () =>
      Promise.all(
        [["missing-voices"], dictationKey, ["missing-speech"]].map((queryKey) =>
          queryClient.invalidateQueries({ queryKey }),
        ),
      ),
  });
}

/** The download that `useInstallVoices` started, from any screen. */
export function useVoicesInstall() {
  const installs = useMutationState({
    filters: { mutationKey: installVoicesKey },
    select: ({ state }) => ({ isPending: state.status === "pending", error: state.error }),
  });
  return installs.at(-1);
}

/** `audio` is mono, at 16 kHz. */
export function useTranscribe() {
  return useMutation({
    mutationFn: (audio: Float32Array) =>
      callCommand<string>("transcribe", new Float32Array(audio).buffer),
  });
}

/** A quick guess at what was said so far, while the user is still speaking. */
export function transcribeDraft(audio: Float32Array) {
  return callCommand<string>("transcribe_draft", new Float32Array(audio).buffer);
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

export type DictationModel = "small" | "largeV3Turbo";
export type DictationProvider = "local" | "elevenLabs";
export type SpeechProvider = "local" | "elevenLabs";
export type ElevenLabsModel = "v4" | "v3" | "multilingualV2" | "flashV2_5";

export interface VoiceSettings {
  speechProvider: SpeechProvider;
  elevenlabsModel: ElevenLabsModel;
  elevenlabsVoiceId: string;
  dictationProvider: DictationProvider;
  dictationModel: DictationModel;
  /** `null` lets dictation detect the spoken language. */
  language: string | null;
  readAloud: boolean;
  speedPercent: number;
  sendPauseMs: number;
  pushToTalk: string;
  /** The key itself stays in the backend. */
  elevenlabsKeySaved: boolean;
  /** Permissions of the saved key that AgentHub does not need. */
  elevenlabsKeyExtraPermissions: string[];
}

const settingsKey = ["voice-settings"];

export function useVoiceSettings() {
  return useQuery({
    queryKey: settingsKey,
    queryFn: () => callCommand<VoiceSettings>("get_voice_settings"),
  });
}

export interface ElevenLabsVoice {
  id: string;
  name: string;
}

/** The voices of the user's account, once the key is saved. */
export function useElevenLabsVoices(enabled: boolean) {
  return useQuery({
    queryKey: ["elevenlabs-voices"],
    queryFn: () => callCommand<ElevenLabsVoice[]>("list_elevenlabs_voices"),
    enabled,
  });
}

export function useSaveElevenLabsKey() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (apiKey: string | null) => callCommand<VoiceSettings>("set_elevenlabs_api_key", { apiKey }),
    onSuccess: (saved) => queryClient.setQueryData(settingsKey, saved),
  });
}

export function useRecheckElevenLabsKey() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<VoiceSettings>("recheck_elevenlabs_api_key"),
    onSuccess: (saved) => queryClient.setQueryData(settingsKey, saved),
  });
}

export function useSaveVoiceSettings() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (settings: VoiceSettings) => callCommand<VoiceSettings>("set_voice_settings", { settings }),
    onSuccess: (saved) => {
      queryClient.setQueryData(settingsKey, saved);
      return Promise.all([dictationKey, ["missing-voices"], ["missing-speech"]].map((queryKey) => queryClient.invalidateQueries({ queryKey })));
    },
  });
}
