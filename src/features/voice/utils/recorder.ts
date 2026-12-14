export interface Recording {
  /** Ends the recording and returns it, mono at 16 kHz. */
  stop: () => Promise<Float32Array>;
  cancel: () => void;
}

const SAMPLE_RATE = 16_000;

export async function startRecording(): Promise<Recording> {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
  const context = new AudioContext({ sampleRate: SAMPLE_RATE });
  const source = context.createMediaStreamSource(stream);
  // ScriptProcessor is old, but it runs in every webview without loading a worklet file.
  const processor = context.createScriptProcessor(4096, 1, 1);
  const chunks: Float32Array[] = [];
  processor.onaudioprocess = (event) => chunks.push(new Float32Array(event.inputBuffer.getChannelData(0)));
  source.connect(processor);
  processor.connect(context.destination);

  function release() {
    processor.disconnect();
    source.disconnect();
    stream.getTracks().forEach((track) => track.stop());
    void context.close();
  }

  return {
    stop: async () => {
      release();
      const audio = new Float32Array(chunks.reduce((length, chunk) => length + chunk.length, 0));
      let offset = 0;
      for (const chunk of chunks) {
        audio.set(chunk, offset);
        offset += chunk.length;
      }
      return audio;
    },
    cancel: release,
  };
}

/** Why the microphone could not be opened, in the user's words. */
export function describeMicrophoneError(error: unknown): string {
  const name = error instanceof DOMException ? error.name : "";
  if (name === "NotAllowedError") return "O microfone foi bloqueado. Libere o acesso e tente de novo.";
  if (name === "NotFoundError" || name === "NotReadableError") {
    return "Não encontrei um microfone. No Windows, confira em Configurações > Privacidade > Microfone se os apps podem usá-lo.";
  }
  return `Não consegui abrir o microfone: ${String(error)}`;
}
