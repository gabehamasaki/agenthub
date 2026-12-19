/// How fast the agents speak, as a percentage of the normal pace.
pub const SPEED_PERCENTS: [u32; 5] = [75, 100, 125, 150, 200];
const MIN_SEND_PAUSE_MS: u32 = 500;
const MAX_SEND_PAUSE_MS: u32 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceSettings {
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
    #[error("Velocidade inválida: {0}%.")]
    Speed(u32),
    #[error("A pausa antes de enviar deve ficar entre 0,5 s e 10 s.")]
    SendPause,
    #[error("Escolha ao menos uma tecla para apertar e falar.")]
    PushToTalk,
}

impl VoiceSettings {
    pub fn new(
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
            language: None,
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
        let result = VoiceSettings::new(None, false, 110, 1500, "Ctrl+Alt".into());
        assert_eq!(result, Err(VoiceSettingsError::Speed(110)));
    }

    #[test]
    fn rejects_a_send_pause_that_is_too_short() {
        let result = VoiceSettings::new(None, false, 100, 100, "Ctrl+Alt".into());
        assert_eq!(result, Err(VoiceSettingsError::SendPause));
    }

    #[test]
    fn rejects_an_empty_push_to_talk() {
        let result = VoiceSettings::new(None, false, 100, 1500, "  ".into());
        assert_eq!(result, Err(VoiceSettingsError::PushToTalk));
    }

    #[test]
    fn a_blank_language_means_automatic() {
        let settings =
            VoiceSettings::new(Some(" ".into()), false, 100, 1500, "Ctrl+Alt".into()).unwrap();
        assert_eq!(settings.language, None);
    }
}
