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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceSettings {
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
    #[error("Escolha ao menos uma tecla para apertar e falar.")]
    PushToTalk,
}

impl VoiceSettings {
    pub fn new(
        dictation_provider: DictationProvider,
        dictation_model: DictationModel,
        language: Option<String>,
        read_aloud: bool,
        speed_percent: u32,
        send_pause_ms: u32,
        push_to_talk: String,
    ) -> Result<Self, VoiceSettingsError> {
        if !SPEED_PERCENTS.contains(&speed_percent) {
            return Err(VoiceSettingsError::Speed(speed_percent));
        }
        if !(MIN_SEND_PAUSE_MS..=MAX_SEND_PAUSE_MS).contains(&send_pause_ms) {
            return Err(VoiceSettingsError::SendPause);
        }
        let push_to_talk = push_to_talk.trim().to_string();
        if push_to_talk.is_empty() {
            return Err(VoiceSettingsError::PushToTalk);
        }
        Ok(Self {
            dictation_provider,
            dictation_model,
            language: language.filter(|language| !language.trim().is_empty()),
            read_aloud,
            speed_percent,
            send_pause_ms,
            push_to_talk,
        })
    }
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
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

    #[test]
    fn rejects_a_speed_outside_the_options() {
        let result = VoiceSettings::new(
            DictationProvider::Local,
            DictationModel::Small,
            None,
            false,
            110,
            1500,
            "Ctrl+Alt".into(),
        );
        assert_eq!(result, Err(VoiceSettingsError::Speed(110)));
    }

    #[test]
    fn rejects_a_send_pause_that_is_too_short() {
        let result = VoiceSettings::new(
            DictationProvider::Local,
            DictationModel::Small,
            None,
            false,
            100,
            100,
            "Ctrl+Alt".into(),
        );
        assert_eq!(result, Err(VoiceSettingsError::SendPause));
    }

    #[test]
    fn rejects_an_empty_push_to_talk() {
        let result = VoiceSettings::new(
            DictationProvider::Local,
            DictationModel::Small,
            None,
            false,
            100,
            1500,
            "  ".into(),
        );
        assert_eq!(result, Err(VoiceSettingsError::PushToTalk));
    }

    #[test]
    fn dictation_keeps_assuming_portuguese_until_changed() {
        assert_eq!(VoiceSettings::default().language.as_deref(), Some("pt"));
    }

    #[test]
    fn every_provider_is_found_by_its_id() {
        for provider in DictationProvider::ALL {
            assert_eq!(DictationProvider::from_id(provider.id()), Some(provider));
        }
    }

    #[test]
    fn every_model_is_found_by_its_id() {
        for model in DictationModel::ALL {
            assert_eq!(DictationModel::from_id(model.id()), Some(model));
        }
        assert_eq!(DictationModel::from_id("tiny"), None);
    }

    #[test]
    fn a_blank_language_means_automatic() {
        let settings = VoiceSettings::new(
            DictationProvider::Local,
            DictationModel::Small,
            Some(" ".into()),
            false,
            100,
            1500,
            "Ctrl+Alt".into(),
        )
        .unwrap();
        assert_eq!(settings.language, None);
    }
}
