use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use tokio::{io::AsyncWriteExt, process::Command};

use super::process::windowless;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

use crate::{
    application::ports::{Speech, SpeechError},
    domain::{
        voice::{Speaker, Voice},
        voice_settings::DictationModel,
    },
};

/// What one feature needs on disk. Each one is downloaded once, the first time it is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoicePart {
    /// Whisper, which turns speech into text.
    Dictation(DictationModel),
    /// Piper, which reads text aloud with a speaker's model.
    Engine,
    Speaker(Speaker),
}

pub(super) struct Download {
    pub url: &'static str,
    pub file: &'static str,
    /// Checked after the download, so a changed or broken file is never used.
    pub bytes: u64,
}

impl VoicePart {
    pub fn for_voice(voice: Voice) -> [VoicePart; 2] {
        [VoicePart::Engine, VoicePart::Speaker(voice.speaker())]
    }

    /// The engine and every speaker, so that each agent already has its voice.
    pub fn every_voice() -> Vec<VoicePart> {
        let speakers = Speaker::ALL.map(VoicePart::Speaker);
        [VoicePart::Engine].into_iter().chain(speakers).collect()
    }

    fn downloads(self) -> Vec<Download> {
        match self {
            VoicePart::Dictation(DictationModel::Small) => vec![Download {
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin",
                file: "ggml-small.bin",
                bytes: 487_601_967,
            }],
            VoicePart::Dictation(DictationModel::LargeV3Turbo) => vec![Download {
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin",
                file: "ggml-large-v3-turbo-q5_0.bin",
                bytes: 574_041_195,
            }],
            VoicePart::Engine if cfg!(windows) => vec![Download {
                url: "https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_windows_amd64.zip",
                file: "piper.zip",
                bytes: 22_477_236,
            }],
            VoicePart::Engine => vec![Download {
                url: "https://github.com/rhasspy/piper/releases/download/2023.11.14-2/piper_linux_x86_64.tar.gz",
                file: "piper.tar.gz",
                bytes: 26_460_462,
            }],
            VoicePart::Speaker(speaker) => {
                let (model, bytes) = speaker_model(speaker);
                vec![
                    Download {
                        url: model.url,
                        file: model.file,
                        bytes,
                    },
                    Download {
                        url: model.config_url,
                        file: model.config_file,
                        bytes: 0,
                    },
                ]
            }
        }
    }

    /// The file that exists only once the part is ready.
    fn marker(self) -> &'static str {
        match self {
            VoicePart::Dictation(DictationModel::Small) => "ggml-small.bin",
            VoicePart::Dictation(DictationModel::LargeV3Turbo) => "ggml-large-v3-turbo-q5_0.bin",
            VoicePart::Engine if cfg!(windows) => "piper/piper.exe",
            VoicePart::Engine => "piper/piper",
            VoicePart::Speaker(speaker) => speaker_model(speaker).0.config_file,
        }
    }

    /// Rounded, to tell the user before downloading.
    pub fn megabytes(self) -> u64 {
        let bytes: u64 = self.downloads().iter().map(|download| download.bytes).sum();
        bytes.div_ceil(1_000_000)
    }
}

struct SpeakerModel {
    url: &'static str,
    file: &'static str,
    config_url: &'static str,
    config_file: &'static str,
}

// The voices are pinned to the release that the Piper engine above can read.
macro_rules! speaker_model {
    ($path:literal, $name:literal) => {
        SpeakerModel {
            url: concat!(
                "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/pt/pt_BR/",
                $path,
                "/",
                $name,
                ".onnx"
            ),
            file: concat!($name, ".onnx"),
            config_url: concat!(
                "https://huggingface.co/rhasspy/piper-voices/resolve/v1.0.0/pt/pt_BR/",
                $path,
                "/",
                $name,
                ".onnx.json"
            ),
            config_file: concat!($name, ".onnx.json"),
        }
    };
}

fn speaker_model(speaker: Speaker) -> (SpeakerModel, u64) {
    match speaker {
        Speaker::Cadu => (
            speaker_model!("cadu/medium", "pt_BR-cadu-medium"),
            62_950_044,
        ),
        Speaker::Faber => (
            speaker_model!("faber/medium", "pt_BR-faber-medium"),
            63_201_294,
        ),
        Speaker::Jeff => (
            speaker_model!("jeff/medium", "pt_BR-jeff-medium"),
            62_950_044,
        ),
        Speaker::Edresson => (
            speaker_model!("edresson/low", "pt_BR-edresson-low"),
            63_104_526,
        ),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum VoiceError {
    #[error("the download failed: {0}")]
    Download(String),
    #[error("{0} came with {1} bytes instead of {2}")]
    WrongSize(&'static str, u64, u64),
    #[error("the voice is not downloaded yet")]
    NotInstalled,
    #[error("speech is only available on Linux and Windows for now")]
    Unsupported,
    #[error("nothing was heard")]
    NothingHeard,
    #[error("the ElevenLabs API key was not accepted")]
    InvalidKey,
    #[error("{0}")]
    MissingPermissions(String),
    #[error("no ElevenLabs API key was saved")]
    MissingKey,
    #[error("ElevenLabs failed: {0}")]
    Cloud(String),
    #[error("the speech engine failed: {0}")]
    Engine(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub struct DownloadProgress {
    pub received: u64,
    pub total: u64,
}

/// Downloads, Whisper and Piper, all on the user's machine.
pub struct VoiceKit {
    folder: PathBuf,
    /// Loading Whisper takes a moment, so it stays in memory after the first dictation.
    whisper: Mutex<Option<(DictationModel, Arc<WhisperContext>)>>,
    installing: tokio::sync::Mutex<()>,
    /// Whisper uses every core it is given, so two runs at once make each other crawl.
    running: tokio::sync::Mutex<()>,
    /// Set while the final text waits for its turn, so a draft still running gives it up.
    finishing: Arc<AtomicBool>,
}

impl VoiceKit {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            whisper: Mutex::default(),
            installing: tokio::sync::Mutex::default(),
            running: tokio::sync::Mutex::default(),
            finishing: Arc::default(),
        }
    }

    pub fn missing(&self, parts: &[VoicePart]) -> Vec<VoicePart> {
        parts
            .iter()
            .copied()
            .filter(|part| !self.folder.join(part.marker()).exists())
            .collect()
    }

    /// Downloads what is missing, one part at a time. Calls made meanwhile wait for this one.
    pub async fn install(
        &self,
        parts: &[VoicePart],
        progress: impl Fn(DownloadProgress) + Send + Sync + 'static,
    ) -> Result<(), VoiceError> {
        let _installing = self.installing.lock().await;
        let missing = self.missing(parts);
        if missing.contains(&VoicePart::Engine) && !cfg!(any(target_os = "linux", windows)) {
            return Err(VoiceError::Unsupported);
        }
        let total = missing
            .iter()
            .map(|part| part.megabytes() * 1_000_000)
            .sum();
        let folder = self.folder.clone();
        let progress = Arc::new(progress);
        tokio::task::spawn_blocking(move || {
            fs::create_dir_all(&folder)?;
            let mut received = 0;
            for part in missing {
                for download in part.downloads() {
                    let report = |bytes| {
                        progress(DownloadProgress {
                            received: received + bytes,
                            total,
                        })
                    };
                    received += fetch(&download, &folder, report)?;
                }
                if part == VoicePart::Engine {
                    unpack(VoicePart::Engine.downloads()[0].file, &folder)?;
                }
                if part == VoicePart::Dictation(DictationModel::Small) {
                    remove_if_present(&folder.join(OLD_DICTATION_MODEL))?;
                }
            }
            Ok(())
        })
        .await
        .map_err(|error| VoiceError::Engine(error.to_string()))?
    }

    /// `audio` is mono, at 16 kHz.
    pub async fn transcribe(
        &self,
        model: DictationModel,
        language: Option<String>,
        audio: Vec<f32>,
    ) -> Result<String, VoiceError> {
        self.finishing.store(true, Ordering::Relaxed);
        let _running = self.running.lock().await;
        self.finishing.store(false, Ordering::Relaxed);
        self.run_whisper(model, language, audio, threads(), None)
            .await
    }

    /// A quick guess at the recording so far, shown while the user is still speaking. Only the
    /// last 30 seconds are read, so each guess takes about the same time however long the user
    /// talks.
    pub async fn transcribe_draft(
        &self,
        model: DictationModel,
        language: Option<String>,
        mut audio: Vec<f32>,
    ) -> Result<String, VoiceError> {
        // A guess made while another run is busy would only slow that one down.
        let Ok(_running) = self.running.try_lock() else {
            return Err(VoiceError::NothingHeard);
        };
        audio.drain(..audio.len().saturating_sub(DRAFT_SAMPLES));
        self.run_whisper(
            model,
            language,
            audio,
            draft_threads(),
            Some(Arc::clone(&self.finishing)),
        )
        .await
    }

    async fn run_whisper(
        &self,
        model: DictationModel,
        language: Option<String>,
        mut audio: Vec<f32>,
        threads: i32,
        give_up: Option<Arc<AtomicBool>>,
    ) -> Result<String, VoiceError> {
        let context = self.whisper(model)?;
        // Whisper skips anything under a second, so a quick "sim" would come back as nothing heard.
        audio.resize(audio.len().max(MIN_DICTATION_SAMPLES), 0.0);
        let text = tokio::task::spawn_blocking(move || {
            let mut state = context
                .create_state()
                .map_err(|error| VoiceError::Engine(error.to_string()))?;
            let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
            params.set_language(Some(language.as_deref().unwrap_or("auto")));
            if language.as_deref() == Some("pt") {
                params.set_initial_prompt(DICTATION_PROMPT);
            }
            params.set_n_threads(threads);
            params.set_print_progress(false);
            params.set_print_realtime(false);
            params.set_print_timestamps(false);
            params.set_suppress_blank(true);
            params.set_no_context(true);
            // Without this, a segment that looks wrong is decoded again up to five times, which on
            // a slow processor can take minutes.
            params.set_temperature_inc(0.0);
            if let Some(give_up) = give_up {
                params.set_abort_callback_safe(move || give_up.load(Ordering::Relaxed));
            }
            state
                .full(params, &audio)
                .map_err(|error| VoiceError::Engine(error.to_string()))?;
            let mut text = String::new();
            for index in 0..state.full_n_segments() {
                let Some(segment) = state.get_segment(index) else {
                    continue;
                };
                let words = segment
                    .to_str_lossy()
                    .map_err(|error| VoiceError::Engine(error.to_string()))?;
                text.push_str(&words);
            }
            Ok::<_, VoiceError>(text)
        })
        .await
        .map_err(|error| VoiceError::Engine(error.to_string()))??;
        let text = text.trim();
        // Whisper writes what it heard between brackets when it heard no words.
        if text.is_empty() || text.starts_with('[') || text.starts_with('(') {
            return Err(VoiceError::NothingHeard);
        }
        Ok(text.to_owned())
    }

    fn whisper(&self, model: DictationModel) -> Result<Arc<WhisperContext>, VoiceError> {
        let mut loaded = self.whisper.lock().expect("loading whisper panicked");
        if let Some((loaded_model, context)) = loaded.as_ref()
            && *loaded_model == model
        {
            return Ok(Arc::clone(context));
        }
        let model_file = self.folder.join(VoicePart::Dictation(model).marker());
        if !model_file.exists() {
            return Err(VoiceError::NotInstalled);
        }
        // Without a logging backend, this keeps Whisper's progress out of the app's output.
        whisper_rs::install_logging_hooks();
        let context =
            WhisperContext::new_with_params(&model_file, WhisperContextParameters::default())
                .map_err(|error| VoiceError::Engine(error.to_string()))?;
        let (_, context) = loaded.insert((model, Arc::new(context)));
        Ok(Arc::clone(context))
    }

    async fn synthesize(
        &self,
        text: &str,
        voice: Voice,
        speed_percent: u32,
    ) -> Result<Vec<u8>, VoiceError> {
        if !self.missing(&VoicePart::for_voice(voice)).is_empty() {
            return Err(VoiceError::NotInstalled);
        }
        let (model, _) = speaker_model(voice.speaker());
        let config = fs::read_to_string(self.folder.join(model.config_file))?;
        let rate = sample_rate(&config)?;
        let pitch = voice.pitch_percent();
        // A slower reading played faster sounds higher at the same pace, and the other way round.
        let length_scale = format!("{:.2}", f64::from(pitch) / f64::from(speed_percent));
        let mut piper = Command::from(windowless(self.folder.join(VoicePart::Engine.marker())))
            .arg("--model")
            .arg(self.folder.join(model.file))
            .args(["--length_scale", &length_scale, "--output_raw", "--quiet"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let mut stdin = piper.stdin.take().expect("stdin is piped");
        let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
        let text = lines.collect::<Vec<_>>().join("\n");
        stdin.write_all(text.as_bytes()).await?;
        drop(stdin);
        let output = piper.wait_with_output().await?;
        if !output.status.success() || output.stdout.is_empty() {
            let detail = String::from_utf8_lossy(&output.stderr);
            return Err(VoiceError::Engine(detail.trim().to_owned()));
        }
        Ok(wav(&output.stdout, rate * pitch / 100))
    }
}

impl Speech for VoiceKit {
    async fn read_aloud(
        &self,
        text: &str,
        voice: Voice,
        speed_percent: u32,
    ) -> Result<Vec<u8>, SpeechError> {
        self.synthesize(text, voice, speed_percent)
            .await
            .map_err(|error| match error {
                VoiceError::NotInstalled => SpeechError::NotInstalled,
                error => SpeechError::Failed(error.to_string()),
            })
    }
}

/// Earlier versions dictated with the base model, which made too many mistakes in Portuguese.
const OLD_DICTATION_MODEL: &str = "ggml-base.bin";

const MIN_DICTATION_SAMPLES: usize = 16_000 + 1_600;

/// One window of Whisper, which reads audio 30 seconds at a time.
const DRAFT_SAMPLES: usize = 16_000 * 30;

/// Whisper copies the style of what came before: punctuated Portuguese, and the words of the app
/// spelled the way the team writes them.
const DICTATION_PROMPT: &str = "Olá! Crie uma tarefa no board para o agente revisar o PR, \
    rodar os testes e fazer o deploy. O CEO vai planejar o projeto no Git.";

fn remove_if_present(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// A draft is only a guess, repeated every couple of seconds: half the processor, so that the
/// app and the user's other programs keep running smoothly while they talk.
fn draft_threads() -> i32 {
    (threads() / 2).clamp(1, 4)
}

fn threads() -> i32 {
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    i32::try_from(cores.min(8)).unwrap_or(4)
}

/// Writes to a `.part` file first, so an interrupted download is never taken as done.
pub(super) fn fetch(
    download: &Download,
    folder: &Path,
    progress: impl Fn(u64),
) -> Result<u64, VoiceError> {
    let target = folder.join(download.file);
    let partial = folder.join(format!("{}.part", download.file));
    let mut response = ureq::get(download.url)
        .call()
        .map_err(|error| VoiceError::Download(error.to_string()))?;
    let mut reader = response.body_mut().as_reader();
    let mut file = File::create(&partial)?;
    let mut buffer = vec![0; 1 << 16];
    let mut received = 0;
    let mut reported = 0;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| VoiceError::Download(error.to_string()))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        received += read as u64;
        if received - reported >= 1 << 20 {
            reported = received;
            progress(received);
        }
    }
    file.sync_all()?;
    if download.bytes > 0 && received != download.bytes {
        fs::remove_file(&partial)?;
        return Err(VoiceError::WrongSize(
            download.file,
            received,
            download.bytes,
        ));
    }
    fs::rename(partial, target)?;
    Ok(received)
}

/// Windows 10 and later ship a `tar` that also opens zip files.
pub(super) fn unpack(file: &str, folder: &Path) -> Result<(), VoiceError> {
    let archive = folder.join(file);
    let status = windowless("tar")
        .arg("-xf")
        .arg(&archive)
        .arg("-C")
        .arg(folder)
        .status()?;
    if !status.success() {
        return Err(VoiceError::Engine(format!("could not unpack {file}")));
    }
    fs::remove_file(archive)?;
    Ok(())
}

fn sample_rate(config: &str) -> Result<u32, VoiceError> {
    let config: serde_json::Value =
        serde_json::from_str(config).map_err(|error| VoiceError::Engine(error.to_string()))?;
    config["audio"]["sample_rate"]
        .as_u64()
        .and_then(|rate| u32::try_from(rate).ok())
        .ok_or_else(|| VoiceError::Engine("the voice has no sample rate".into()))
}

/// Mono, 16-bit samples, as Piper writes them.
pub fn wav(samples: &[u8], sample_rate: u32) -> Vec<u8> {
    let length = u32::try_from(samples.len()).unwrap_or(u32::MAX);
    let mut wav = Vec::with_capacity(samples.len() + 44);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(length + 36).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&length.to_le_bytes());
    wav.extend_from_slice(samples);
    wav
}
