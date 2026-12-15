export interface Recording {
  /** What was recorded so far, mono at 16 kHz, without stopping. */
  snapshot: () => Promise<Float32Array>;
  /** Ends the recording and returns it, mono at 16 kHz. */
  stop: () => Promise<Float32Array>;
  cancel: () => void;
}

const SAMPLE_RATE = 16_000;

export async function startRecording(): Promise<Recording> {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1 } });
  // Opened at the microphone's own rate: some webviews ignore a requested rate or resample it badly,
  // and Whisper then hears sped-up or muffled speech.
  const context = new AudioContext();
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

  function recorded() {
    const audio = new Float32Array(chunks.reduce((length, chunk) => length + chunk.length, 0));
    let offset = 0;
    for (const chunk of chunks) {
      audio.set(chunk, offset);
      offset += chunk.length;
    }
    return toWhisperRate(audio, context.sampleRate);
  }

  return {
    snapshot: recorded,
    stop: async () => {
      const audio = recorded();
      release();
      return audio;
    },
    cancel: release,
  };
}

async function toWhisperRate(audio: Float32Array<ArrayBuffer>, sampleRate: number): Promise<Float32Array> {
  if (sampleRate === SAMPLE_RATE || audio.length === 0) return audio;
  const length = Math.ceil((audio.length * SAMPLE_RATE) / sampleRate);
  const offline = new OfflineAudioContext(1, length, SAMPLE_RATE);
  const buffer = offline.createBuffer(1, audio.length, sampleRate);
  buffer.copyToChannel(audio, 0);
  const source = offline.createBufferSource();
  source.buffer = buffer;
  source.connect(offline.destination);
  source.start();
  const rendered = await offline.startRendering();
  return rendered.getChannelData(0);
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
