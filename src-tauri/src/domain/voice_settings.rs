/// How fast the agents speak, as a percentage of the normal pace.
pub const SPEED_PERCENTS: [u32; 5] = [75, 100, 125, 150, 200];
const MIN_SEND_PAUSE_MS: u32 = 500;
const MAX_SEND_PAUSE_MS: u32 = 10_000;

/// The Whisper model that turns speech into text on this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DictationModel {
    /// Fast on the CPU.
    #[default]
    Small,
    /// More accurate and slower.
    LargeV3Turbo,
}

impl DictationModel {
    pub const ALL: [DictationModel; 2] = [DictationModel::Small, DictationModel::LargeV3Turbo];

    pub fn id(self) -> &'static str {
        match self {
            DictationModel::Small => "small",
            DictationModel::LargeV3Turbo => "largeV3Turbo",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|model| model.id() == id)
    }
}

/// Where speech is turned into text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DictationProvider {
    /// Whisper, on this computer.
    #[default]
    Local,
    /// ElevenLabs Scribe, with the user's own API key.
    ElevenLabs,
}

impl DictationProvider {
    pub const ALL: [DictationProvider; 2] =
        [DictationProvider::Local, DictationProvider::ElevenLabs];

    pub fn id(self) -> &'static str {
        match self {
            DictationProvider::Local => "local",
            DictationProvider::ElevenLabs => "elevenLabs",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|provider| provider.id() == id)
    }
}

/// Where text is turned into speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpeechProvider {
    /// Piper, on this computer.
    #[default]
    Local,
    /// ElevenLabs, with the user's own API key.
    ElevenLabs,
}

impl SpeechProvider {
    pub const ALL: [SpeechProvider; 2] = [SpeechProvider::Local, SpeechProvider::ElevenLabs];

    pub fn id(self) -> &'static str {
        match self {
            SpeechProvider::Local => "local",
            SpeechProvider::ElevenLabs => "elevenLabs",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|provider| provider.id() == id)
    }
}

/// The ElevenLabs model that reads the answers aloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ElevenLabsModel {
    #[default]
    V4,
    V3,
    MultilingualV2,
    FlashV2_5,
}

impl ElevenLabsModel {
    pub const ALL: [ElevenLabsModel; 4] = [
        ElevenLabsModel::V4,
        ElevenLabsModel::V3,
        ElevenLabsModel::MultilingualV2,
        ElevenLabsModel::FlashV2_5,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ElevenLabsModel::V4 => "v4",
            ElevenLabsModel::V3 => "v3",
            ElevenLabsModel::MultilingualV2 => "multilingualV2",
            ElevenLabsModel::FlashV2_5 => "flashV2_5",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|model| model.id() == id)
    }

    /// The name that the ElevenLabs API knows it by.
    pub fn api_id(self) -> &'static str {
        match self {
            ElevenLabsModel::V4 => "eleven_v4",
            ElevenLabsModel::V3 => "eleven_v3",
            ElevenLabsModel::MultilingualV2 => "eleven_multilingual_v2",
            ElevenLabsModel::FlashV2_5 => "eleven_flash_v2_5",
        }
    }

    /// Eleven v4 and v3 ignore the speed, so the app must not promise it.
    pub fn applies_speed(self) -> bool {
        matches!(
            self,
            ElevenLabsModel::MultilingualV2 | ElevenLabsModel::FlashV2_5
        )
    }
}

/// George, one of the voices every ElevenLabs account has.
pub const DEFAULT_ELEVENLABS_VOICE: &str = "JBFqnCBsd6RMkjVDRZzb";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceSettings {
    pub speech_provider: SpeechProvider,
    pub elevenlabs_model: ElevenLabsModel,
    pub elevenlabs_voice_id: String,
    pub dictation_provider: DictationProvider,
    pub dictation_model: DictationModel,
    /// `None` lets dictation detect the spoken language.
    pub language: Option<String>,
    pub read_aloud: bool,
    pub speed_percent: u32,
    /// Silence that ends a message in a voice conversation.
    pub send_pause_ms: u32,
    /// Keys held to talk, joined by `+`.
    pub push_to_talk: String,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum VoiceSettingsError {
    #[error("Modelo de ditado desconhecido.")]
    UnknownModel,
    #[error("Provedor de ditado desconhecido.")]
    UnknownProvider,
    #[error("Velocidade inválida: {0}%.")]
    Speed(u32),
    #[error("A pausa antes de enviar deve ficar entre 0,5 s e 10 s.")]
    SendPause,
    #[error("Escolha uma voz da ElevenLabs.")]
    BlankVoice,
    #[error("Provedor de voz desconhecido.")]
    UnknownSpeechProvider,
    #[error("Modelo de voz desconhecido.")]
    UnknownSpeechModel,
    #[error("Escolha ao menos uma tecla para apertar e falar.")]
    PushToTalk,
}

impl VoiceSettings {
    pub fn validated(self) -> Result<Self, VoiceSettingsError> {
        if !SPEED_PERCENTS.contains(&self.speed_percent) {
            return Err(VoiceSettingsError::Speed(self.speed_percent));
        }
        if !(MIN_SEND_PAUSE_MS..=MAX_SEND_PAUSE_MS).contains(&self.send_pause_ms) {
            return Err(VoiceSettingsError::SendPause);
        }
        let push_to_talk = self.push_to_talk.trim().to_string();
        if push_to_talk.is_empty() {
            return Err(VoiceSettingsError::PushToTalk);
        }
        let elevenlabs_voice_id = self.elevenlabs_voice_id.trim().to_string();
        if elevenlabs_voice_id.is_empty() {
            return Err(VoiceSettingsError::BlankVoice);
        }
        Ok(Self {
            language: self.language.filter(|language| !language.trim().is_empty()),
            push_to_talk,
            elevenlabs_voice_id,
            ..self
        })
    }
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
            speech_provider: SpeechProvider::default(),
            elevenlabs_model: ElevenLabsModel::default(),
            elevenlabs_voice_id: DEFAULT_ELEVENLABS_VOICE.to_string(),
            dictation_provider: DictationProvider::default(),
            dictation_model: DictationModel::default(),
            // Dictation always assumed Portuguese before this was a setting.
            language: Some("pt".to_string()),
            read_aloud: false,
            speed_percent: 100,
            send_pause_ms: 1500,
            push_to_talk: "Ctrl+Alt".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(change: impl FnOnce(&mut VoiceSettings)) -> Result<VoiceSettings, VoiceSettingsError> {
        let mut settings = VoiceSettings::default();
        change(&mut settings);
        settings.validated()
    }

    #[test]
    fn the_defaults_are_valid() {
        assert!(VoiceSettings::default().validated().is_ok());
    }

    #[test]
    fn rejects_a_speed_outside_the_options() {
        let result = with(|settings| settings.speed_percent = 110);
        assert_eq!(result, Err(VoiceSettingsError::Speed(110)));
    }

    #[test]
    fn rejects_a_send_pause_that_is_too_short() {
        let result = with(|settings| settings.send_pause_ms = 100);
        assert_eq!(result, Err(VoiceSettingsError::SendPause));
    }

    #[test]
    fn rejects_an_empty_push_to_talk() {
        let result = with(|settings| settings.push_to_talk = "  ".into());
        assert_eq!(result, Err(VoiceSettingsError::PushToTalk));
    }

    #[test]
    fn rejects_a_blank_elevenlabs_voice() {
        let result = with(|settings| settings.elevenlabs_voice_id = " ".into());
        assert_eq!(result, Err(VoiceSettingsError::BlankVoice));
    }

    #[test]
    fn a_blank_language_means_automatic() {
        let settings = with(|settings| settings.language = Some(" ".into())).unwrap();
        assert_eq!(settings.language, None);
    }

    #[test]
    fn dictation_keeps_assuming_portuguese_until_changed() {
        assert_eq!(VoiceSettings::default().language.as_deref(), Some("pt"));
    }

    #[test]
    fn every_option_is_found_by_its_id() {
        for provider in DictationProvider::ALL {
            assert_eq!(DictationProvider::from_id(provider.id()), Some(provider));
        }
        for provider in SpeechProvider::ALL {
            assert_eq!(SpeechProvider::from_id(provider.id()), Some(provider));
        }
        for model in DictationModel::ALL {
            assert_eq!(DictationModel::from_id(model.id()), Some(model));
        }
        for model in ElevenLabsModel::ALL {
            assert_eq!(ElevenLabsModel::from_id(model.id()), Some(model));
        }
        assert_eq!(DictationModel::from_id("tiny"), None);
    }

    #[test]
    fn only_some_elevenlabs_models_apply_the_speed() {
        assert!(!ElevenLabsModel::V4.applies_speed());
        assert!(ElevenLabsModel::FlashV2_5.applies_speed());
    }
}
